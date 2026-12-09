use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editor_can_create_drafts_but_cannot_publish(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'editor'"
    )
    .insert()
    .await?;

    let mut input = json!({
        "post_type": "event", "title": "Open day", "slug": "open-day",
        "status": "draft", "visibility": "public",
        "metadata": { "event_start_date": "2027-01-01", "venue_ar": "قاعة" }
    });
    app.post("/admin/posts")
        .acting_as(&user)
        .json(input.clone())
        .await
        .assert_redirect();
    app.assert_database_has("posts", json!({ "slug": "open-day", "status": "draft" }))
        .await;

    input["status"] = json!("published");
    input["slug"] = json!("publish-attempt");
    app.post("/admin/posts")
        .acting_as(&user)
        .json(input)
        .await
        .assert_forbidden();
    app.assert_database_missing("posts", json!({ "slug": "publish-attempt" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn editors_can_restore_a_draft_revision(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!("INSERT INTO role_user (user_id, role_id) SELECT {id}, id FROM roles WHERE name = 'editor'")
        .insert()
        .await?;
    let mut input = json!({ "post_type": "news", "title": "First title", "slug": "draft",
        "status": "draft", "visibility": "public" });
    app.post("/admin/posts")
        .acting_as(&user)
        .json(input.clone())
        .await
        .assert_redirect();
    let post = db::query!("SELECT id FROM posts WHERE slug = 'draft'")
        .scalar::<i64>()
        .await?
        .unwrap();
    input["title"] = json!("Revised title");
    app.put(format!("/admin/posts/{post}"))
        .acting_as(&user)
        .json(input)
        .await
        .assert_redirect();
    let revision = db::query!("SELECT id FROM post_revisions WHERE post_id = {post}")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.post(format!("/admin/posts/{post}/revisions/{revision}/restore"))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.assert_database_has("posts", json!({ "id": post, "title": "First title" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn saved_content_and_public_pages_strip_active_html(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!("INSERT INTO role_user (user_id, role_id) SELECT {id}, id FROM roles WHERE name = 'content-manager'")
        .insert()
        .await?;
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({
            "post_type": "news", "title": "Formatting", "slug": "formatting",
            "status": "published", "visibility": "public",
            "content": "<p><strong>Formatted</strong></p><script>unsafe-marker</script>"
        }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "posts",
        json!({ "slug": "formatting", "content": "<p><strong>Formatted</strong></p>" }),
    )
    .await;
    app.get("/api/v1/posts/news/formatting")
        .await
        .assert_ok()
        .assert_json_path("data.content", "<p><strong>Formatted</strong></p>")
        .assert_dont_see("unsafe-marker");
    Ok(())
}
