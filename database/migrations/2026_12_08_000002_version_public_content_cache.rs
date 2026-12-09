use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE TABLE cms_public_version (
            singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
            version bigint NOT NULL DEFAULT 1
        );
        INSERT INTO cms_public_version DEFAULT VALUES;
        CREATE FUNCTION cms_bump_public_version() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            UPDATE cms_public_version SET version = version + 1;
            RETURN NULL;
        END;
        $$;
        CREATE TRIGGER posts_public_version AFTER INSERT OR UPDATE OR DELETE ON posts
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER post_types_public_version AFTER INSERT OR UPDATE OR DELETE ON post_types
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER postmeta_public_version AFTER INSERT OR UPDATE OR DELETE ON postmeta
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER terms_public_version AFTER INSERT OR UPDATE OR DELETE ON terms
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER term_links_public_version AFTER INSERT OR UPDATE OR DELETE ON term_relationships
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER menus_public_version AFTER INSERT OR UPDATE OR DELETE ON menus
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER menu_items_public_version AFTER INSERT OR UPDATE OR DELETE ON menu_items
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER taxonomies_public_version AFTER INSERT OR UPDATE OR DELETE ON taxonomies
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();
        CREATE TRIGGER settings_public_version AFTER INSERT OR UPDATE OR DELETE ON settings
            FOR EACH STATEMENT EXECUTE FUNCTION cms_bump_public_version();")
        .unprepared().await?;
    Ok(())
}
