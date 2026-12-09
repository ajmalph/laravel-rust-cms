use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route
        .get("/media/{id}", crate::http::handlers::public_content::media)
        .middleware(crate::http::middleware::public_cms::public_cms);
    route
        .get("/content/{kind}/{slug}", crate::http::handlers::public_content::page)
        .middleware(crate::http::middleware::public_cms::public_cms);
    route
        .get("/sitemap.xml", crate::http::handlers::public_content::sitemap)
        .middleware(crate::http::middleware::public_cms::public_cms);
    super::admin::routes(route);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
