use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::{
    actions::access,
    models::{ActivityLog, User},
};

#[laravel::query]
pub struct Filters {
    #[default = 1]
    page: u32,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    access::require(actor.id, "activity_logs.view").await?;
    let permissions = access::permissions(actor.id).await?;
    let page = filters.page.clamp(1, 100_000);
    let rows = ActivityLog::query()
        .with(ActivityLog::user)
        .order_by(ActivityLog::created_at.desc())
        .order_by(ActivityLog::id.desc())
        .offset(u64::from(page - 1) * 30)
        .limit(31)
        .get()
        .await?;
    let entries: Vec<_> = rows
        .iter()
        .take(30)
        .map(|entry| {
            json!({
                "id": entry.id,
                "action": entry.action,
                "module": entry.module,
                "subject_id": entry.subject_id,
                "description": entry.description,
                "user": entry.user.try_loaded().and_then(Option::as_ref).map(|user| &user.name),
                "created_at": entry.created_at,
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Activity",
        props! { entries, page, next => rows.len() > 30, permissions },
    )
    .encrypt_history(true))
}
