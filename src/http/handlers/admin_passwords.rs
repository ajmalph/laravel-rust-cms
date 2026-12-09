use laravel::auth::{Auth, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[validate(required, email, max_length(255))]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required, max_length(255))]
    token: String,
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Admin/SignIn", props! { mode => "forgot" })
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email.to_lowercase()).await?;
    Ok(Redirect::back().with("status", "If that email has an account, a reset link has been sent."))
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(link): Query<ResetLink>) -> Page {
    inertia::render("Admin/SignIn", props! { mode => "reset", token, email => link.email })
}

pub async fn update(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords
        .reset(&form.email.to_lowercase(), &form.token, &form.password)
        .await?;
    Ok(Redirect::to("/admin/login").with("status", "Password reset. You can now sign in."))
}

pub async fn change(auth: Auth<User>, Valid(form): Valid<ChangePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    Ok(Redirect::back().with("status", "Password changed. Other sessions have been signed out."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    current_password: Password,
}

pub async fn revoke_other_sessions(auth: Auth<User>, Valid(form): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.current_password).await?;
    Ok(Redirect::back().with("status", "Other sessions have been signed out."))
}
