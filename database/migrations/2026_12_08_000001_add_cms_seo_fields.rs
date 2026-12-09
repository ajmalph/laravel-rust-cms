use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE FUNCTION cms_add_seo_fields() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            INSERT INTO post_type_fields (post_type_id, field_key, label, field_type, is_translatable, sort_order)
            VALUES (NEW.id, 'seo_title', 'SEO title', 'string', true, 901),
                (NEW.id, 'seo_description', 'SEO description', 'string', true, 902),
                (NEW.id, 'seo_keywords', 'SEO keywords', 'string', true, 903),
                (NEW.id, 'seo_canonical', 'Canonical URL', 'url', true, 904),
                (NEW.id, 'seo_og_title', 'Open Graph title', 'string', true, 905),
                (NEW.id, 'seo_og_description', 'Open Graph description', 'string', true, 906),
                (NEW.id, 'seo_og_image', 'Open Graph image', 'media', true, 907),
                (NEW.id, 'seo_robots', 'Robots directives', 'string', true, 908);
            RETURN NEW;
        END;
        $$;
        CREATE TRIGGER cms_post_type_seo AFTER INSERT ON post_types
            FOR EACH ROW EXECUTE FUNCTION cms_add_seo_fields();
        INSERT INTO post_type_fields (post_type_id, field_key, label, field_type, is_translatable, sort_order)
        SELECT t.id, f.key, f.label, f.kind, true, f.position
        FROM post_types t CROSS JOIN (VALUES
            ('seo_title','SEO title','string',901),
            ('seo_description','SEO description','string',902),
            ('seo_keywords','SEO keywords','string',903),
            ('seo_canonical','Canonical URL','url',904),
            ('seo_og_title','Open Graph title','string',905),
            ('seo_og_description','Open Graph description','string',906),
            ('seo_og_image','Open Graph image','media',907),
            ('seo_robots','Robots directives','string',908)
        ) AS f(key, label, kind, position)
        ON CONFLICT (post_type_id, field_key) DO NOTHING;"
    ).unprepared().await?;
    Ok(())
}
