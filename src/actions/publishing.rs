use laravel::db;

pub async fn publish_due() -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    db::query!(
        "WITH promoted AS (
        UPDATE posts p SET status = 'published', updated_at = {now}
        FROM post_types t WHERE t.name = p.post_type AND t.status
            AND p.status = 'scheduled' AND p.deleted_at IS NULL AND p.published_at <= {now}
        RETURNING p.id
    ) INSERT INTO activity_logs (action, module, subject_type, subject_id, description)
        SELECT 'published', 'posts', 'posts', id, 'Published on schedule' FROM promoted"
    )
    .insert()
    .await?;
    Ok(())
}
