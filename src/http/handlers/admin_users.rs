use laravel::auth::{Authenticated, Passwords};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, create, update as update_model};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::{
    actions::access,
    models::{Permission, Role, Session, User},
};

#[laravel::query]
pub struct Filters {
    search: Option<String>,
    status: Option<String>,
    sort: Option<String>,
    #[default = 1]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UserUpdate {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(required)]
    status: String,
    role_ids: Option<Vec<i64>>,
    permission_ids: Option<Vec<i64>>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    access::require(actor.id, "users.view").await?;
    let permissions = access::permissions(actor.id).await?;
    let elevated = access::is_super(actor.id as i64).await?;
    let search = filters.search.as_deref().unwrap_or("");
    let status = filters.status.as_deref().unwrap_or("");
    let sort = filters.sort.as_deref().unwrap_or("recent");
    let page = filters.page.clamp(1, 100_000);
    let mut query = User::query()
        .with((User::roles, User::permissions))
        .filter(User::deleted_at.is_null());
    if !status.is_empty() {
        query = query.filter(User::status.eq(status));
    }
    if !search.is_empty() {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }
    query = match sort {
        "name" => query.order_by(User::sort_name.asc()),
        "login" => query
            .order_by(User::login_missing.asc())
            .order_by(User::last_login_at.desc()),
        _ => query,
    };
    let records = query
        .order_by(User::id.desc())
        .offset(u64::from(page - 1) * 25)
        .limit(26)
        .get()
        .await?;
    let users: Vec<_> = records
        .iter()
        .take(25)
        .map(|user| {
            json!({
                "id": user.id, "name": user.name, "email": user.email, "status": user.status,
                "created_at": user.created_at, "last_login_at": user.last_login_at,
                "can_edit": elevated || (user.roles.is_empty() && user.permissions.is_empty()),
                "role_ids": user.roles.iter().map(|role| role.id).collect::<Vec<_>>(),
                "permission_ids": user.permissions.iter().map(|permission| permission.id).collect::<Vec<_>>(),
            })
        })
        .collect();
    let roles = if elevated {
        Some(Role::query().order_by(Role::label).get().await?)
    } else {
        None
    };
    let choices = if elevated {
        Some(Permission::query().order_by(Permission::name).get().await?)
    } else {
        None
    };
    Ok(inertia::render(
        "Admin/Users",
        props! {
            users, roles, choices, permissions, page,
            next => records.len() > 25, search, status_filter => status, sort,
        },
    )
    .encrypt_history(true))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<NewUser>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "users.create").await?;
    db::transaction(async |_| {
        let user = create!(User {
            name: &form.name,
            email: &form.email,
            password: &form.password,
        })
        .await?;
        access::audit(actor.id, "created", "users", user.id as i64).await
    })
    .await?;
    Ok(Redirect::back().with("status", "User created."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<UserUpdate>,
) -> laravel::Result<Redirect> {
    if !matches!(form.status.as_str(), "active" | "inactive") {
        invalid!(status => "Choose an account status.");
    }

    db::transaction(async |_| {
        access::lock_assignments().await?;
        access::require(actor.id, "users.update").await?;
        let mut user = protect_target(actor.id, id).await?;
        if !access::is_super(actor.id as i64).await? && (form.role_ids.is_some() || form.permission_ids.is_some()) {
            laravel::abort!(403);
        }

        let roles = if let Some(ids) = &form.role_ids {
            let ids: Vec<u64> = ids.iter().filter_map(|id| u64::try_from(*id).ok()).collect();
            Some(Role::query().filter(Role::id.is_in(ids)).get().await?)
        } else {
            None
        };
        if form.status == "inactive"
            || roles
                .as_ref()
                .is_some_and(|roles| !roles.iter().any(|role| role.name == "super-administrator"))
        {
            protect_last_super(id).await?;
        }
        update_model!(user {
            name: &form.name,
            status: &form.status
        })
        .await?;
        if form.status == "inactive" {
            Session::query().filter(Session::user_id.eq(id)).delete().await?;
        }
        if let Some(roles) = roles {
            let ids: Vec<_> = roles.into_iter().map(|role| role.id).collect();
            user.roles().sync(&ids).await?;
        }
        if let Some(ids) = &form.permission_ids {
            let ids: Vec<u64> = ids.iter().filter_map(|id| u64::try_from(*id).ok()).collect();
            let allowed = Permission::query()
                .filter(Permission::id.is_in(ids))
                .pluck(Permission::id)
                .await?;
            user.permissions().sync(&allowed).await?;
        }
        access::audit(actor.id, "updated", "users", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "User updated."))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        access::lock_assignments().await?;
        access::require(actor.id, "users.delete").await?;
        let mut user = protect_target(actor.id, id).await?;
        protect_last_super(id).await?;
        update_model!(user {
            deleted_at: laravel::now().timestamp(),
            status: "inactive"
        })
        .await?;
        Session::query().filter(Session::user_id.eq(id)).delete().await?;
        access::audit(actor.id, "deleted", "users", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "User deleted."))
}

pub async fn reset(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    passwords: Passwords<User>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "users.update").await?;
    let user = protect_target(actor.id, id).await?;
    passwords.send_reset_link(&user.email).await?;
    access::audit(actor.id, "requested password reset", "users", id).await?;
    Ok(Redirect::back().with("status", "Password reset requested."))
}

async fn protect_target(actor: u64, target: i64) -> laravel::Result<User> {
    let id = u64::try_from(target).ok().or_abort(404)?;
    let user = User::query()
        .with((User::roles, User::permissions))
        .filter(User::id.eq(id) & User::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)?;
    if (!user.roles.is_empty() || !user.permissions.is_empty()) && !access::is_super(actor as i64).await? {
        laravel::abort!(403);
    }
    Ok(user)
}

async fn protect_last_super(id: i64) -> laravel::Result<()> {
    if access::is_super(id).await? {
        let other = User::query()
            .filter(
                User::id.ne(id as u64)
                    & User::status.eq("active")
                    & User::deleted_at.is_null()
                    & User::roles.exists_where(Role::name.eq("super-administrator")),
            )
            .exists()
            .await?;
        if !other {
            invalid!(status => "Keep at least one active super administrator.");
        }
    }
    Ok(())
}
