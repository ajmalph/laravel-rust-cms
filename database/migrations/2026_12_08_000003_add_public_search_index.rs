use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE INDEX posts_public_search_idx ON posts USING gin (
         to_tsvector('simple', coalesce(title, '') || ' ' || coalesce(title_ar, '') || ' ' ||
             coalesce(excerpt, '') || ' ' || coalesce(excerpt_ar, '') || ' ' ||
             coalesce(content, '') || ' ' || coalesce(content_ar, ''))
         ) WHERE deleted_at IS NULL AND visibility = 'public' AND status = 'published'")
        .statement().await?;
    Ok(())
}
