use crate::http::handlers::public_content;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .middleware(Throttle::per_minute(120).bucket("cms-public"))
        .middleware(crate::http::middleware::public_cms::public_cms)
        .group(|route| {
            route.get("/v1/posts", public_content::index);
            route.get("/v1/posts/{kind}", public_content::by_type);
            route.get("/v1/posts/{kind}/{slug}", public_content::show);
            route.get("/v1/search", public_content::index);
            route.get("/v1/menus/{location}", public_content::menu);
            route.get("/v1/taxonomies/{taxonomy}", public_content::taxonomy);
            route.get("/v1/settings", public_content::settings);
        });

    route.fallback(async || laravel::abort(404));
}
