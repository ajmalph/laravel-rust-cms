use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::Relation;
use serde_json::{Value, json};

use crate::{
    actions::access,
    models::{ActivityLog, Post, User},
};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let permissions = access::permissions(user.id).await?;
    let mut statistics = json!({});
    let recent_posts = if permissions.iter().any(|name| name == "posts.view") {
        let visible = Post::deleted_at.is_null();
        statistics = json!({
            "content": Post::query().filter(visible.clone()).count().await?,
            "published": Post::query().filter(visible.clone() & Post::status.eq("published")).count().await?,
            "drafts": Post::query().filter(visible.clone() & Post::status.eq("draft")).count().await?,
        });
        Post::query()
            .filter(visible)
            .order_by(Post::updated_at.desc())
            .order_by(Post::id.desc())
            .limit(6)
            .get()
            .await?
            .into_iter()
            .map(|post| {
                json!({
                    "id": post.id, "title": post.title, "status": post.status, "updated_at": post.updated_at,
                })
            })
            .collect::<Vec<Value>>()
    } else {
        Vec::new()
    };
    if permissions.iter().any(|name| name == "users.view") {
        statistics["users"] = json!(
            User::query()
                .filter(User::deleted_at.is_null() & (User::roles.exists() | User::permissions.exists()))
                .count()
                .await?
        );
    }
    let recent_activity = if permissions.iter().any(|name| name == "activity_logs.view") {
        ActivityLog::query()
            .order_by(ActivityLog::created_at.desc())
            .order_by(ActivityLog::id.desc())
            .limit(6)
            .get()
            .await?
            .into_iter()
            .map(|entry| {
                json!({
                    "id": entry.id, "module": entry.module, "action": entry.action, "created_at": entry.created_at,
                })
            })
            .collect::<Vec<Value>>()
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { user, permissions, statistics, recent_posts, recent_activity },
    )
    .encrypt_history(true))
}
