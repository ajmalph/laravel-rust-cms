use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<ProfileForm>,
) -> laravel::Result<Redirect> {
    update!(User::query().filter(
        User::id.eq(actor.id) & User::status.eq("active") & User::deleted_at.is_null()
    ) { name: form.name })
    .await?;
    Ok(Redirect::back().with("status", "Profile updated."))
}
