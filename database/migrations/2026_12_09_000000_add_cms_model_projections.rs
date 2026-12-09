use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, r#"
        ALTER TABLE users
            ADD COLUMN sort_name text GENERATED ALWAYS AS (lower(name)) STORED,
            ADD COLUMN login_missing boolean GENERATED ALWAYS AS (last_login_at IS NULL) STORED;
        ALTER TABLE posts ADD COLUMN sort_title text GENERATED ALWAYS AS (lower(title)) STORED;
        ALTER TABLE activity_logs ALTER COLUMN ip_address TYPE text USING host(ip_address);

        CREATE TABLE cms_menu_write_lock (id bigint PRIMARY KEY CHECK (id = 1));
        INSERT INTO cms_menu_write_lock VALUES (1);

        CREATE INDEX posts_public_model_search_idx ON posts USING gin ((
            to_tsvector('simple', coalesce(title, '')) ||
            to_tsvector('simple', coalesce(title_ar, '')) ||
            to_tsvector('simple', coalesce(excerpt, '')) ||
            to_tsvector('simple', coalesce(excerpt_ar, '')) ||
            to_tsvector('simple', coalesce(content, '')) ||
            to_tsvector('simple', coalesce(content_ar, ''))
        )) WHERE deleted_at IS NULL AND visibility = 'public' AND status = 'published';

        CREATE VIEW cms_sitemap_posts AS
        SELECT id, post_type, slug, slug_ar FROM posts;

        CREATE VIEW cms_post_media_references AS
        SELECT m.id, m.post_id, m.meta_key, m.meta_value AS media_value,
            bool_or(f.status AND (m.meta_key = f.field_key OR f.is_translatable)) AS enabled
        FROM postmeta m JOIN posts p ON p.id = m.post_id
        JOIN post_types t ON t.name = p.post_type
        JOIN post_type_fields f ON f.post_type_id = t.id AND f.field_type = 'media'
            AND m.meta_key IN (f.field_key, f.field_key || '_ar')
        GROUP BY m.id;

        CREATE VIEW cms_revision_media_references AS
        SELECT r.id, r.snapshot->'featured_image_id' AS media_value
        FROM post_revisions r WHERE r.snapshot->'featured_image_id' IS NOT NULL
        UNION ALL
        SELECT r.id, item.value FROM post_revisions r
        CROSS JOIN LATERAL jsonb_each(CASE WHEN jsonb_typeof(r.snapshot->'metadata') = 'object'
            THEN r.snapshot->'metadata' ELSE jsonb_build_object() END) item;
    "#).unprepared().await?;
    Ok(())
}
