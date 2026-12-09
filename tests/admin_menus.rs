use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn menu_rejects_circular_nesting(app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let user = actor.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {user}, id FROM roles WHERE name = 'administrator'"
    )
    .insert()
    .await?;
    let menu = db::query!("INSERT INTO menus (name, slug, location) VALUES ('Menu', 'menu', 'header') RETURNING id")
        .insert_returning()
        .await?
        .unwrap()
        .try_get::<i64>("id")?;
    let path = format!("/admin/menus/{menu}/items");
    let mut item =
        json!({ "title": "Parent", "link_type": "custom", "url": "/news", "target": "_self", "status": true });
    app.post(&path)
        .acting_as(&actor)
        .json(item.clone())
        .await
        .assert_redirect();
    let parent = db::query!("SELECT id FROM menu_items WHERE menu_id = {menu} AND title = 'Parent'")
        .scalar::<i64>()
        .await?
        .unwrap();
    item["title"] = json!("Child");
    item["parent_id"] = json!(parent);
    app.post(&path)
        .acting_as(&actor)
        .json(item.clone())
        .await
        .assert_redirect();
    let child = db::query!("SELECT id FROM menu_items WHERE menu_id = {menu} AND title = 'Child'")
        .scalar::<i64>()
        .await?
        .unwrap();
    item["parent_id"] = json!(child);
    app.put(format!("{path}/{parent}"))
        .acting_as(&actor)
        .json(item)
        .await
        .assert_status(422);
    app.assert_database_has("menu_items", json!({ "id": parent, "parent_id": null }))
        .await;
    Ok(())
}

#[laravel::test]
async fn public_menu_hides_links_to_drafts_and_keeps_localized_children(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let id = author.id as i64;
    db::query!("INSERT INTO menus (name, name_ar, slug, location) VALUES ('Main', 'القائمة', 'main', 'header')")
        .insert()
        .await?;
    db::query!(
        "INSERT INTO posts (post_type, title, slug, author_id, updated_by) VALUES ('page','Draft','draft',{id},{id})"
    )
    .insert()
    .await?;
    let menu = db::query!("SELECT id FROM menus WHERE slug = 'main'")
        .scalar::<i64>()
        .await?
        .unwrap();
    let parent = db::query!(
        "INSERT INTO menu_items (menu_id, title, link_type, url)
        VALUES ({menu},'News','custom','/news') RETURNING id"
    )
    .insert_returning()
    .await?
    .unwrap()
    .try_get::<i64>("id")?;
    db::query!(
        "INSERT INTO menu_items (menu_id, parent_id, title, title_ar, link_type, url)
        VALUES ({menu}, {parent}, 'Archive', 'الأرشيف', 'custom', '/archive')"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO menu_items (menu_id, title, link_type, post_id)
        SELECT {menu},'Hidden draft link','post',id FROM posts WHERE slug = 'draft'"
    )
    .insert()
    .await?;

    app.get("/api/v1/menus/header?language=ar")
        .await
        .assert_ok()
        .assert_json_path("data.name", "القائمة")
        .assert_json_path("data.items.0.children.0.title", "الأرشيف")
        .assert_dont_see("Hidden draft link");
    Ok(())
}

#[laravel::test]
async fn menu_move_places_item_at_the_requested_sibling_position(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let user = editor.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {user}, id FROM roles WHERE name = 'administrator'"
    )
    .insert()
    .await?;
    let menu = db::query!("INSERT INTO menus (name, slug, location) VALUES ('Main', 'main', 'header') RETURNING id")
        .insert_returning()
        .await?
        .unwrap()
        .try_get::<i64>("id")?;
    db::query!("INSERT INTO menu_items (menu_id, title, link_type, url)
        VALUES ({menu}, 'Archive', 'custom', '/archive'), ({menu}, 'News', 'custom', '/news'), ({menu}, 'About', 'custom', '/about')")
        .insert().await?;
    let item = db::query!("SELECT id FROM menu_items WHERE menu_id = {menu} AND title = 'About'")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.put(format!("/admin/menus/{menu}/items/{item}"))
        .acting_as(&editor)
        .json(
            json!({ "title": "About", "url": "/about", "link_type": "custom", "target": "_self",
            "status": true, "position": 1 }),
        )
        .await
        .assert_redirect();
    app.get("/api/v1/menus/header")
        .await
        .assert_ok()
        .assert_json_path("data.items.0.title", "Archive")
        .assert_json_path("data.items.1.title", "About")
        .assert_json_path("data.items.2.title", "News");
    Ok(())
}
