use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    admin_activity, admin_dashboard, admin_media, admin_menus, admin_passwords, admin_post_types, admin_posts,
    admin_profile, admin_roles, admin_sessions, admin_settings, admin_taxonomies, admin_users,
};
use crate::http::middleware::admin::admin_access;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/admin/login", admin_sessions::create);
        route
            .post("/admin/login", admin_sessions::store)
            .middleware(Throttle::per_minute(5).bucket("admin-login"));
        route.get("/admin/forgot-password", admin_passwords::create);
        route
            .post("/admin/forgot-password", admin_passwords::store)
            .middleware(Throttle::per_minute(5).bucket("admin-forgot-password"));
        route.get("/admin/reset-password/{token}", admin_passwords::edit);
        route
            .post("/admin/reset-password", admin_passwords::update)
            .middleware(Throttle::per_minute(5).bucket("admin-reset-password"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/admin/logout", admin_sessions::destroy);
        route.middleware(admin_access).group(|route| {
            route.get("/admin", admin_dashboard::show);
            route.get("/admin/activity", admin_activity::index);
            route.put("/admin/profile", admin_profile::update);
            route
                .post("/admin/sessions/revoke-others", admin_passwords::revoke_other_sessions)
                .middleware(Throttle::per_minute(5).bucket("admin-session-revoke"));
            route.get("/admin/media", admin_media::index);
            route
                .post("/admin/media", admin_media::store)
                .middleware(LimitUploads::megabytes(21));
            route.get("/admin/media/{id}", admin_media::show);
            route.get("/admin/media/{id}/thumbnail", admin_media::thumbnail);
            route.delete("/admin/media/{id}", admin_media::destroy);
            route.get("/admin/taxonomies", admin_taxonomies::index);
            route.post("/admin/taxonomies", admin_taxonomies::store);
            route.put("/admin/taxonomies/{id}", admin_taxonomies::update);
            route.put("/admin/taxonomies/{id}/terms/{term}", admin_taxonomies::update_term);
            route.post("/admin/taxonomies/{id}/terms", admin_taxonomies::store_term);
            route.get("/admin/settings", admin_settings::index);
            route.post("/admin/settings", admin_settings::store);
            route.get("/admin/menus", admin_menus::index);
            route.post("/admin/menus", admin_menus::store);
            route.put("/admin/menus/{id}", admin_menus::update);
            route.delete("/admin/menus/{id}", admin_menus::destroy);
            route.post("/admin/menus/{menu}/items", admin_menus::store_item);
            route.put("/admin/menus/{menu}/items/{id}", admin_menus::update_item);
            route.delete("/admin/menus/{menu}/items/{id}", admin_menus::destroy_item);
            route.get("/admin/posts", admin_posts::index);
            route.get("/admin/posts/create", admin_posts::create);
            route.post("/admin/posts", admin_posts::store);
            route.post("/admin/posts/bulk", admin_posts::bulk);
            route.post("/admin/posts/reorder", admin_posts::reorder);
            route.get("/admin/posts/{id}", admin_posts::edit);
            route.put("/admin/posts/{id}", admin_posts::update);
            route.post("/admin/posts/{id}/duplicate", admin_posts::duplicate);
            route.post(
                "/admin/posts/{id}/revisions/{revision}/restore",
                admin_posts::restore_revision,
            );
            route.delete("/admin/posts/{id}", admin_posts::destroy);
            route.post("/admin/posts/{id}/restore", admin_posts::restore);
            route.get("/admin/post-types", admin_post_types::index);
            route.post("/admin/post-types", admin_post_types::store);
            route.put("/admin/post-types/{id}", admin_post_types::update);
            route.get("/admin/roles", admin_roles::index);
            route.post("/admin/roles", admin_roles::store);
            route.put("/admin/roles/{id}", admin_roles::update);
            route.delete("/admin/roles/{id}", admin_roles::destroy);
            route.get("/admin/users", admin_users::index);
            route.post("/admin/users", admin_users::store);
            route.put("/admin/users/{id}", admin_users::update);
            route.delete("/admin/users/{id}", admin_users::destroy);
            route
                .post("/admin/users/{id}/password-reset", admin_users::reset)
                .middleware(Throttle::per_minute(5).bucket("admin-user-password-reset"));
            route
                .post("/admin/password", admin_passwords::change)
                .middleware(Throttle::per_minute(5).bucket("admin-password"));
        });
    });
}
