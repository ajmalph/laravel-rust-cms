use app::models::User;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{db, storage};

#[laravel::test]
async fn media_upload_generates_thumbnail_and_protects_references(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let owner = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {owner}, id FROM roles WHERE name = 'administrator'"
    )
    .insert()
    .await?;
    app.post("/admin/media")
        .acting_as(&user)
        .attach("file", Attachment::fake_image("cover.png", 640, 480))
        .await
        .assert_redirect();
    let uploaded = app
        .post("/admin/media")
        .acting_as(&user)
        .header("Accept", "application/json")
        .attach("file", Attachment::fake_image("inline.png", 64, 64))
        .await;
    let inline_id = db::query!("SELECT id FROM media WHERE uploaded_by = {owner} AND original_name = 'inline.png'")
        .scalar::<i64>()
        .await?
        .unwrap();
    uploaded
        .assert_status(201)
        .assert_json(json!({ "id": inline_id, "original_name": "inline.png" }));
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({
            "post_type": "page", "title": "Inline upload", "slug": "inline-upload",
            "status": "draft", "visibility": "public", "featured_image_id": inline_id,
        }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "posts",
        json!({
            "slug": "inline-upload", "featured_image_id": inline_id,
        }),
    )
    .await;
    let media = db::query!(
        "SELECT id, file_path, width, height FROM media WHERE uploaded_by = {owner} AND original_name = 'cover.png'"
    )
    .select_one()
    .await?
    .unwrap();
    let path: String = media.try_get("file_path")?;
    let id: i64 = media.try_get("id")?;
    assert_eq!(media.try_get::<i32>("width")?, 640);
    assert_eq!(media.try_get::<i32>("height")?, 480);
    disk.assert_exists(&path).await;
    disk.assert_exists(&format!("{path}.thumb.webp")).await;
    app.get(format!("/admin/media/{id}/thumbnail"))
        .acting_as(&user)
        .await
        .assert_ok();
    app.get(format!("/media/{id}")).await.assert_not_found();

    db::query!(
        "INSERT INTO posts (post_type, title, slug, author_id, updated_by, featured_image_id, status, published_at)
        VALUES ('page', 'Cover', 'cover', {owner}, {owner}, {id}, 'published', now())"
    )
    .insert()
    .await?;
    app.get(format!("/media/{id}")).await.assert_ok();
    app.delete(format!("/admin/media/{id}"))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(422);
    disk.assert_exists(&path).await;
    Ok(())
}
