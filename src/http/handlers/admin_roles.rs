use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update as update_model};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::{
    actions::access,
    models::{Permission, Role, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct RoleForm {
    #[validate(required, max_length(100))]
    label: String,
    permission_ids: Option<Vec<i64>>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    access::require(actor.id, "roles.manage").await?;
    let permissions = access::permissions(actor.id).await?;
    let can_edit = access::is_super(actor.id as i64).await?;
    let roles: Vec<_> = Role::query()
        .with(Role::permissions)
        .order_by(Role::id)
        .get()
        .await?
        .into_iter()
        .map(|role| {
            json!({
                "id": role.id, "name": role.name, "label": role.label,
                "permission_ids": role.permissions.iter().map(|permission| permission.id).collect::<Vec<_>>(),
            })
        })
        .collect();
    let choices = Permission::query().order_by(Permission::name).get().await?;
    Ok(inertia::render("Admin/Roles", props! { roles, choices, permissions, can_edit }).encrypt_history(true))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<RoleForm>,
) -> laravel::Result<Redirect> {
    let name = form
        .label
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
    if !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') {
        invalid!(label => "Use letters, digits, spaces or hyphens.");
    }
    db::transaction(async |_| {
        access::lock_assignments().await?;
        authorize_changes(actor.id, &form).await?;
        if Role::query().filter(Role::name.eq(&name)).exists().await? {
            invalid!(label => "A role with that name already exists.");
        }
        let role = create!(Role {
            name: &name,
            label: &form.label
        })
        .await?;
        assign(&role, &form).await?;
        access::audit(actor.id, "created", "roles", role.id as i64).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Role created."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<RoleForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        access::lock_assignments().await?;
        authorize_changes(actor.id, &form).await?;
        let mut role = Role::find_or_fail(id).await?;
        if role.name == "super-administrator" {
            laravel::abort!(403);
        }
        update_model!(role { label: &form.label }).await?;
        assign(&role, &form).await?;
        access::audit(actor.id, "updated", "roles", id as i64).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Role updated."))
}

async fn authorize_changes(actor: u64, form: &RoleForm) -> laravel::Result<()> {
    access::require(actor, "roles.manage").await?;
    if !access::is_super(actor as i64).await? {
        laravel::abort!(403);
    }
    if form.permission_ids.is_some() {
        access::require(actor, "permissions.manage").await?;
    }
    Ok(())
}

async fn assign(role: &Role, form: &RoleForm) -> laravel::Result<()> {
    if let Some(ids) = &form.permission_ids {
        let ids: Vec<u64> = ids.iter().filter_map(|id| u64::try_from(*id).ok()).collect();
        let allowed = Permission::query()
            .filter(Permission::id.is_in(ids))
            .pluck(Permission::id)
            .await?;
        role.permissions().sync(&allowed).await?;
    }
    Ok(())
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        access::lock_assignments().await?;
        access::require(actor.id, "roles.manage").await?;
        access::require(actor.id, "permissions.manage").await?;
        if !access::is_super(actor.id as i64).await? {
            laravel::abort!(403);
        }
        let role = Role::find_or_fail(id).await?;
        if matches!(
            role.name.as_str(),
            "super-administrator" | "administrator" | "content-manager" | "editor" | "viewer"
        ) {
            invalid!(label => "Default roles cannot be removed.");
        }
        role.delete().await?;
        access::audit(actor.id, "deleted", "roles", id as i64).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Role removed."))
}
