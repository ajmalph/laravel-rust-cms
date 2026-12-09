use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create as create_model, update};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::{
    actions::access,
    models::{ActivityLog, User},
};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Admin/SignIn", props! {})
}

pub async fn store(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email.to_lowercase(), &form.password).await? else {
        invalid!(email => "These credentials do not match our records.");
    };

    if access::permissions(user.id).await?.is_empty() {
        invalid!(email => "These credentials do not match our records.");
    }

    let id = user.id;
    db::transaction(async |_| {
        update!(User::query().filter(User::id.eq(user.id)) { last_login_at: laravel::now().timestamp() }).await?;
        record(id, "login", form.request()).await
    })
    .await?;

    auth.login(&user).await?;
    Ok(Redirect::to("/admin"))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia, request: Request) -> laravel::Result<Redirect> {
    let id = auth.id().await?;
    auth.logout().await?;
    inertia.clear_history();
    if let Some(id) = id {
        record(id, "logout", &request).await?;
    }

    Ok(Redirect::to("/admin/login"))
}

async fn record(id: u64, action: &str, request: &Request) -> laravel::Result<()> {
    let agent: Option<String> = request
        .header("user-agent")
        .map(|agent| agent.chars().take(1024).collect());
    create_model!(ActivityLog {
        user_id: id,
        action: action,
        module: "auth",
        description: action,
        ip_address: request.ip(),
        user_agent: agent,
    })
    .await?;
    Ok(())
}
