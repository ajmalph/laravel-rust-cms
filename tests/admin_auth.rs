use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_dashboard_requires_admin_permissions(app: Application) -> laravel::Result<()> {
    app.get("/admin").await.assert_redirect_to("/admin/login");

    let user = User::factory().create().await?;
    app.get("/admin").acting_as(&user).await.assert_forbidden();

    let id = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'viewer'"
    )
    .insert()
    .await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .has("statistics");

    db::query!("UPDATE users SET status = 'inactive' WHERE id = {id}")
        .update()
        .await?;
    app.get("/admin").acting_as(&user).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn admin_login_records_successful_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'viewer'"
    )
    .insert()
    .await?;
    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin");

    app.assert_database_has("activity_logs", json!({ "user_id": user.id, "action": "login" }))
        .await;
    assert_eq!(
        db::query!("SELECT last_login_at IS NOT NULL FROM users WHERE id = {id}")
            .scalar::<bool>()
            .await?,
        Some(true)
    );
    Ok(())
}

#[laravel::test]
async fn last_super_admin_cannot_be_deactivated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'super-administrator'"
    )
    .insert()
    .await?;
    app.put(format!("/admin/users/{id}"))
        .acting_as(&user)
        .json(json!({ "name": user.name, "status": "inactive", "role_ids": [] }))
        .await
        .assert_status(422);
    app.assert_database_has("users", json!({ "id": id, "status": "active" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn super_admin_can_open_management_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'super-administrator'"
    )
    .insert()
    .await?;

    for (path, component) in [
        ("/admin/users", "Admin/Users"),
        ("/admin/roles", "Admin/Roles"),
        ("/admin/posts", "Admin/Posts"),
        ("/admin/posts/create", "Admin/PostEditor"),
        ("/admin/post-types", "Admin/PostTypes"),
        ("/admin/menus", "Admin/Menus"),
        ("/admin/taxonomies", "Admin/Taxonomies"),
        ("/admin/media", "Admin/Media"),
        ("/admin/settings", "Admin/Settings"),
        ("/admin/activity", "Admin/Activity"),
    ] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }
    Ok(())
}

#[laravel::test]
async fn admin_password_reset_uses_a_single_use_token(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let user = User::factory().create().await?;
    let id = user.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'viewer'"
    )
    .insert()
    .await?;
    app.post("/admin/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<laravel::auth::ResetPasswordEmail>();
    let token = &emails[0].mailable().token;
    let body = json!({ "email": user.email, "token": token,
        "password": "a-new-password-42", "password_confirmation": "a-new-password-42" });
    app.post("/admin/reset-password")
        .json(body.clone())
        .await
        .assert_redirect_to("/admin/login");
    app.post("/admin/reset-password").json(body).await.assert_status(422);
    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "a-new-password-42")])
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn super_admin_can_assign_a_role_and_save_a_setting(app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let member = User::factory().create().await?;
    let id = actor.id as i64;
    db::query!(
        "INSERT INTO role_user (user_id, role_id)
        SELECT {id}, id FROM roles WHERE name = 'super-administrator'"
    )
    .insert()
    .await?;
    let permission = db::query!("SELECT id FROM permissions WHERE name = 'posts.view'")
        .scalar::<i64>()
        .await?
        .unwrap();

    app.post("/admin/roles")
        .acting_as(&actor)
        .json(json!({ "label": "News team", "permission_ids": [permission] }))
        .await
        .assert_redirect();
    let role = db::query!("SELECT id FROM roles WHERE name = 'news-team'")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.put(format!("/admin/users/{}", member.id))
        .acting_as(&actor)
        .json(json!({ "name": member.name, "status": "active", "role_ids": [role] }))
        .await
        .assert_redirect();
    app.get("/admin/posts").acting_as(&member).await.assert_ok();
    app.get("/admin/settings").acting_as(&member).await.assert_forbidden();

    for title in ["First name", "Updated name"] {
        app.post("/admin/settings")
            .acting_as(&actor)
            .json(json!({ "group": "website", "key": "name", "value": json!(title).to_string() }))
            .await
            .assert_redirect();
        app.get("/api/v1/settings").await.assert_ok().assert_json(json!({
            "data": { "website.name": title }
        }));
    }
    Ok(())
}
