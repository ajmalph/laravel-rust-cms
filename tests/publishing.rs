use app::actions::publishing::publish_due;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn scheduled_publishing_promotes_due_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let id = author.id as i64;
    laravel::db::query!(
        "INSERT INTO posts (post_type, title, slug, status, published_at, author_id, updated_by)
        VALUES ('news', 'Due', 'due', 'scheduled', now() - interval '1 minute', {id}, {id}),
            ('news','Later','later','scheduled',now() + interval '1 day',{id},{id})"
    )
    .insert()
    .await?;
    publish_due().await?;
    app.assert_database_has("posts", json!({ "slug": "due", "status": "published" }))
        .await;
    app.assert_database_has("posts", json!({ "slug": "later", "status": "scheduled" }))
        .await;
    app.assert_database_has("activity_logs", json!({ "description": "Published on schedule" }))
        .await;
    Ok(())
}
