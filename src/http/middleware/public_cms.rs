use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::Setting;

#[middleware]
pub async fn public_cms(request: Request, next: Next) -> laravel::Result<Response> {
    let maintenance = Setting::query()
        .filter(
            Setting::group.eq("website")
                & Setting::key.eq("maintenance")
                & Setting::value.eq(serde_json::Value::Bool(true)),
        )
        .exists()
        .await?;
    if maintenance {
        laravel::abort!(503);
    }
    Ok(next.run(request).await)
}
