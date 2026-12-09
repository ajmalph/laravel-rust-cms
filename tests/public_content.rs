use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn public_api_returns_only_public_published_content(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let id = author.id as i64;
    db::query!("INSERT INTO posts (post_type, title, title_ar, slug, slug_ar, status, visibility, published_at, author_id, updated_by)
        VALUES ('news','Public story','خبر','public-story','خبر','published','public',now(),{id},{id}),
            ('news','Draft story',NULL,'draft-story',NULL,'draft','public',NULL,{id},{id}),
            ('news','Private story',NULL,'private-story',NULL,'published','private',now(),{id},{id}),
            ('news','Future story',NULL,'future-story',NULL,'scheduled','public',now() + interval '1 day',{id},{id})")
        .insert().await?;
    db::query!(
        "INSERT INTO postmeta (post_id, meta_key, meta_value)
        SELECT id, 'internal_note', to_jsonb('internal note'::text) FROM posts WHERE slug = 'public-story'"
    )
    .insert()
    .await?;
    app.get("/api/v1/posts?language=ar")
        .await
        .assert_ok()
        .assert_json_path("data.0.title", "خبر")
        .assert_json_path("pagination.has_more", false);
    for slug in ["draft-story", "private-story", "future-story"] {
        app.get(format!("/api/v1/posts/news/{slug}")).await.assert_not_found();
    }
    app.get("/api/v1/posts/news/public-story")
        .await
        .assert_ok()
        .assert_json_path("data.title", "Public story")
        .assert_dont_see("internal_note");
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/content/news/public-story")
        .assert_dont_see("draft-story")
        .assert_dont_see("private-story")
        .assert_dont_see("future-story");
    Ok(())
}

#[laravel::test]
async fn public_settings_exclude_private_keys(app: Application) -> laravel::Result<()> {
    db::query!(
        r#"INSERT INTO settings ("group", key, value, type, is_public) VALUES
        ('website','name',to_jsonb('Example'::text),'string',true),
        ('internal','analytics',to_jsonb('private-config'::text),'string',false)"#
    )
    .insert()
    .await?;
    app.get("/api/v1/settings")
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "website.name": "Example" } }))
        .assert_dont_see("private-config");
    Ok(())
}

#[laravel::test]
async fn public_cache_is_invalidated_when_content_becomes_private(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let id = author.id as i64;
    db::query!(
        "INSERT INTO posts (post_type, title, slug, status, visibility, published_at, author_id, updated_by)
        VALUES ('news','Story','story','published','public',now(),{id},{id})"
    )
    .insert()
    .await?;
    app.get("/api/v1/posts/news/story").await.assert_ok();
    db::query!("UPDATE posts SET visibility = 'private' WHERE slug = 'story'")
        .update()
        .await?;
    app.get("/api/v1/posts/news/story").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn public_models_apply_search_and_category_filters(app: Application) -> laravel::Result<()> {
    use app::models::{Post, Taxonomy, Term};
    use laravel::model::create;

    let author = User::factory().create().await?;
    let category = Taxonomy::query()
        .filter(Taxonomy::name.eq("category"))
        .first()
        .await?
        .unwrap();
    let term = create!(Term {
        taxonomy_id: category.id,
        name: "Transport",
        slug: "transport"
    })
    .await?;
    let id = author.id as i64;
    let published = create!(Post {
        post_type: "news",
        title: "Rail timetable",
        title_ar: "جدول القطارات",
        slug: "rail-timetable",
        status: "published",
        published_at: laravel::now().timestamp(),
        author_id: id,
        updated_by: id,
    })
    .await?;
    published.terms().attach(term.id).await?;
    create!(Post {
        post_type: "news",
        title: "Rail timetable draft",
        slug: "rail-timetable-draft",
        author_id: id,
        updated_by: id,
    })
    .await?;

    app.get("/api/v1/posts?q=%22Rail+timetable%22&category=transport&language=ar&per_page=1")
        .await
        .assert_ok()
        .assert_json_path("data.0.title", "جدول القطارات")
        .assert_json_path("pagination.has_more", false);
    app.get("/api/v1/posts?q=Rail+-timetable&category=transport")
        .await
        .assert_ok()
        .assert_json_path("data", json!([]));
    app.get("/api/v1/taxonomies/category")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "transport");
    Ok(())
}
