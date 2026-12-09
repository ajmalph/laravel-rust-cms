use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::{actions::access, models::User};

#[middleware]
pub async fn admin_access(
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if access::permissions(user.id).await?.is_empty() {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}
