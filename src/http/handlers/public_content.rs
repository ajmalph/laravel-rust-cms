use crate::models::{
    Media, Menu, MenuItem, Post, PostMediaReference, PostType, PublicVersion, Setting, SitemapPost, Taxonomy, Term,
};
use laravel::model::Relation;
use laravel::prelude::*;
use laravel::{cache, db};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[laravel::query]
pub struct Filters {
    language: Option<String>,
    post_type: Option<String>,
    category: Option<String>,
    q: Option<String>,
    #[default = 1]
    page: u32,
    #[default = 20]
    per_page: u32,
}

impl Filters {
    fn arabic(&self) -> bool {
        self.language.as_deref() == Some("ar")
    }
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Value>> {
    listing(filters.post_type.as_deref(), &filters).await
}

pub async fn by_type(Params(kind): Params<String>, Query(filters): Query<Filters>) -> laravel::Result<Json<Value>> {
    require_public_type(&kind).await?;
    listing(Some(&kind), &filters).await
}

async fn listing(kind: Option<&str>, filters: &Filters) -> laravel::Result<Json<Value>> {
    let key = json!([
        "list",
        kind,
        filters.arabic(),
        filters.q,
        filters.category,
        filters.page.clamp(1, 100_000),
        filters.per_page.clamp(1, 100)
    ]);
    cached(key, async || Ok(query_listing(kind, filters).await?.0)).await
}

async fn query_listing(kind: Option<&str>, filters: &Filters) -> laravel::Result<Json<Value>> {
    let page = filters.page.clamp(1, 100_000);
    let size = u64::from(filters.per_page.clamp(1, 100));
    let mut query = Post::query().filter(Post::publicly_visible());
    if let Some(kind) = kind {
        query = query.filter(Post::post_type.eq(kind));
    }
    if let Some(category) = filters.category.as_deref() {
        query = query.filter(Post::terms.exists_where(
            (Term::slug.eq(category) | Term::slug_ar.eq(category))
                & Term::taxonomy.exists_where(Taxonomy::name.eq("category")),
        ));
    }
    if let Some(search) = filters.q.as_deref().filter(|search| !search.is_empty()) {
        query = query.filter(
            db::search(
                ["title", "title_ar", "excerpt", "excerpt_ar", "content", "content_ar"],
                search,
            )
            .language("simple")
            .websearch(),
        );
    }
    let rows = query
        .order_by(Post::sort_order)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .offset(u64::from(page - 1) * size)
        .limit(size + 1)
        .get()
        .await?;
    let has_more = rows.len() > size as usize;
    let data: Vec<_> = rows
        .iter()
        .take(size as usize)
        .map(|post| post_summary(post, filters.arabic()))
        .collect();
    Ok(Json(
        json!({ "data": data, "pagination": { "page": page, "per_page": size, "has_more": has_more } }),
    ))
}

fn localized<'a>(default: &'a str, translated: Option<&'a str>, arabic: bool) -> &'a str {
    if arabic { translated.unwrap_or(default) } else { default }
}

fn optional_localized<'a>(default: Option<&'a str>, translated: Option<&'a str>, arabic: bool) -> Option<&'a str> {
    if arabic { translated.or(default) } else { default }
}

fn post_summary(post: &Post, arabic: bool) -> Value {
    json!({
        "type": post.post_type,
        "title": localized(&post.title, post.title_ar.as_deref(), arabic),
        "slug": localized(&post.slug, post.slug_ar.as_deref(), arabic),
        "excerpt": optional_localized(post.excerpt.as_deref(), post.excerpt_ar.as_deref(), arabic),
        "published_at": post.published_at,
    })
}

pub async fn show(
    Params((kind, slug)): Params<(String, String)>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<Value>> {
    let key = json!(["show", kind, slug, filters.arabic()]);
    cached(key, async || Ok(query_show(&kind, &slug, &filters).await?.0)).await
}

async fn query_show(kind: &str, slug: &str, filters: &Filters) -> laravel::Result<Json<Value>> {
    let arabic = filters.arabic();
    let mut slug_matches = Post::slug.eq(slug);
    if arabic {
        slug_matches = Post::slug_ar.eq(slug) | (Post::slug_ar.is_null() & slug_matches);
    }
    let post = Post::query()
        .with((Post::featured_image, Post::metadata))
        .filter(Post::publicly_visible() & Post::post_type.eq(kind) & slug_matches)
        .first()
        .await?
        .or_abort(404)?;
    let identifiers = [
        "seo_og_image",
        "seo_og_image_ar",
        "attachment",
        "desktop_image",
        "mobile_image",
    ];
    let refs = PostMediaReference::query()
        .filter(
            PostMediaReference::post_id.eq(post.id)
                & PostMediaReference::enabled.eq(true)
                & PostMediaReference::meta_key.is_in(identifiers),
        )
        .get()
        .await?;
    let ids = Media::query()
        .filter(
            Media::id.is_in(
                refs.iter()
                    .filter_map(|entry| entry.media_value.as_i64())
                    .collect::<Vec<_>>(),
            ),
        )
        .pluck(Media::id)
        .await?;
    let media: BTreeMap<_, _> = refs
        .into_iter()
        .filter_map(|entry| {
            let id = entry.media_value.as_i64()?;
            ids.contains(&id).then(|| (entry.meta_key, format!("/media/{id}")))
        })
        .collect();
    let seo_keys = [
        "seo_title",
        "seo_description",
        "seo_keywords",
        "seo_canonical",
        "seo_og_title",
        "seo_og_description",
        "seo_robots",
        "seo_title_ar",
        "seo_description_ar",
        "seo_keywords_ar",
        "seo_canonical_ar",
        "seo_og_title_ar",
        "seo_og_description_ar",
        "seo_robots_ar",
    ];
    let seo: BTreeMap<_, _> = post
        .metadata
        .iter()
        .filter(|item| seo_keys.contains(&item.meta_key.as_str()))
        .filter_map(|item| item.meta_value.as_str().map(|value| (&item.meta_key, value)))
        .collect();

    let mut data = post_summary(&post, arabic);
    data["content"] =
        json!(optional_localized(post.content.as_deref(), post.content_ar.as_deref(), arabic).map(ammonia::clean));
    data["content_format"] = json!("html");
    data["featured_image"] = json!(post.featured_image_id.map(|id| format!("/media/{id}")));
    data["featured_image_alt"] = json!(
        post.featured_image
            .try_loaded()
            .and_then(Option::as_ref)
            .and_then(|image| optional_localized(image.alt_text.as_deref(), image.alt_text_ar.as_deref(), arabic))
    );
    data["media"] = json!(media);
    data["seo"] = json!(seo);
    Ok(Json(json!({ "data": data })))
}

pub async fn menu(Params(location): Params<String>, Query(filters): Query<Filters>) -> laravel::Result<Json<Value>> {
    let key = json!(["menu", location, filters.arabic()]);
    cached(key, async || Ok(query_menu(&location, &filters).await?.0)).await
}

async fn query_menu(location: &str, filters: &Filters) -> laravel::Result<Json<Value>> {
    let arabic = filters.arabic();
    let menu = Menu::query()
        .filter(Menu::status.eq(true) & Menu::location.eq(location))
        .first()
        .await?
        .or_abort(404)?;
    let rows = MenuItem::query()
        .filter(MenuItem::menu_id.eq(menu.id) & MenuItem::status.eq(true))
        .order_by(MenuItem::sort_order)
        .order_by(MenuItem::id)
        .get()
        .await?;
    let posts: BTreeMap<_, _> = Post::query()
        .filter(
            Post::publicly_visible() & Post::id.is_in(rows.iter().filter_map(|item| item.post_id).collect::<Vec<_>>()),
        )
        .get()
        .await?
        .into_iter()
        .map(|post| (post.id, post))
        .collect();
    let name = localized(&menu.name, menu.name_ar.as_deref(), arabic);
    let mut children: BTreeMap<Option<i64>, Vec<(i64, Value)>> = BTreeMap::new();
    for item in rows {
        let url = if item.link_type == "post" {
            let Some(post) = item.post_id.and_then(|id| posts.get(&id)) else {
                continue;
            };
            let slug = localized(&post.slug, post.slug_ar.as_deref(), arabic);
            let language = if arabic { "?language=ar" } else { "" };
            Some(format!("/content/{}/{slug}{language}", post.post_type))
        } else {
            optional_localized(item.url.as_deref(), item.url_ar.as_deref(), arabic).map(str::to_owned)
        };
        children.entry(item.parent_id).or_default().push((
            item.id,
            json!({
                "title": localized(&item.title, item.title_ar.as_deref(), arabic),
                "url": url, "target": item.target, "icon": item.icon, "css_class": item.css_class,
            }),
        ));
    }
    let items = nest_menu(None, &mut children);
    Ok(Json(
        json!({ "data": { "name": name, "location": location, "items": items } }),
    ))
}

fn nest_menu(parent: Option<i64>, children: &mut BTreeMap<Option<i64>, Vec<(i64, Value)>>) -> Vec<Value> {
    children
        .remove(&parent)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, mut item)| {
            item["children"] = json!(nest_menu(Some(id), children));
            item
        })
        .collect()
}

pub async fn taxonomy(
    Params(taxonomy): Params<String>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<Value>> {
    let key = json!([
        "taxonomy",
        taxonomy,
        filters.arabic(),
        filters.page.clamp(1, 100_000),
        filters.per_page.clamp(1, 100)
    ]);
    cached(key, async || Ok(query_taxonomy(&taxonomy, &filters).await?.0)).await
}

async fn query_taxonomy(taxonomy: &str, filters: &Filters) -> laravel::Result<Json<Value>> {
    let arabic = filters.arabic();
    let taxonomy = Taxonomy::query()
        .filter(Taxonomy::name.eq(taxonomy))
        .first()
        .await?
        .or_abort(404)?;
    let page = filters.page.clamp(1, 100_000);
    let size = u64::from(filters.per_page.clamp(1, 100));
    let rows = Term::query()
        .filter(Term::taxonomy_id.eq(taxonomy.id) & Term::posts.exists_where(Post::publicly_visible()))
        .order_by(Term::name)
        .order_by(Term::id)
        .offset(u64::from(page - 1) * size)
        .limit(size + 1)
        .get()
        .await?;
    let has_more = rows.len() > size as usize;
    let data: Vec<_> = rows
        .iter()
        .take(size as usize)
        .map(|term| {
            json!({
                "name": localized(&term.name, term.name_ar.as_deref(), arabic),
                "slug": localized(&term.slug, term.slug_ar.as_deref(), arabic),
            })
        })
        .collect();
    Ok(Json(
        json!({ "data": data, "pagination": { "page": page, "per_page": size, "has_more": has_more } }),
    ))
}

pub async fn settings() -> laravel::Result<Json<Value>> {
    cached(json!(["settings"]), async || Ok(query_settings().await?.0)).await
}

async fn query_settings() -> laravel::Result<Json<Value>> {
    let settings = Setting::query()
        .filter(
            Setting::is_public.eq(true)
                & Setting::group.eq("website")
                & Setting::key.is_in(["name", "footer", "language", "logo", "favicon"]),
        )
        .get()
        .await?;
    let settings: BTreeMap<_, _> = settings
        .into_iter()
        .filter_map(|setting| {
            let value = if matches!(setting.key.as_str(), "logo" | "favicon") {
                if setting.kind != "media" || !setting.value.is_number() {
                    return None;
                }
                json!(format!("/media/{}", setting.value))
            } else {
                setting.value
            };
            Some((format!("website.{}", setting.key), value))
        })
        .collect();
    Ok(Json(json!({ "data": settings })))
}

async fn require_public_type(kind: &str) -> laravel::Result<()> {
    if !PostType::query()
        .filter(PostType::name.eq(kind) & PostType::status.eq(true) & PostType::is_public.eq(true))
        .exists()
        .await?
    {
        laravel::abort!(404);
    }
    Ok(())
}

pub async fn page(
    Params(pair): Params<(String, String)>,
    Query(filters): Query<Filters>,
) -> laravel::Result<laravel::inertia::Page> {
    let arabic = filters.arabic();
    let Json(result) = show(Params(pair), Query(filters)).await?;
    Ok(laravel::inertia::render(
        "PublicContent",
        laravel::inertia::props! {
            post => result["data"].clone(), arabic,
        },
    ))
}

pub async fn sitemap() -> laravel::Result<Response> {
    use std::fmt::Write as _;

    let rows = SitemapPost::query()
        .filter(SitemapPost::id.is_in(Post::query().filter(Post::publicly_visible()).select_column(Post::id)))
        .order_by(SitemapPost::id)
        .limit(25_000)
        .get()
        .await?;
    let base = escape_xml(laravel::config().app.url.trim_end_matches('/'));
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">",
    );
    for row in rows {
        let kind = escape_xml(&row.post_type);
        let slug = row.slug;
        let translated = row.slug_ar;
        let _ = write!(xml, "<url><loc>{base}/content/{kind}/{}</loc></url>", escape_xml(&slug));
        if let Some(slug) = translated {
            let _ = write!(
                xml,
                "<url><loc>{base}/content/{kind}/{}?language=ar</loc></url>",
                escape_xml(&slug)
            );
        }
    }
    xml.push_str("</urlset>");
    Ok(xml
        .with_header("content-type", "application/xml; charset=utf-8")
        .into_response())
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\"', "&quot;")
        .replace('\'', "&apos;")
}

async fn cached<Fut: Future<Output = laravel::Result<Value>> + Send>(
    key: Value,
    load: impl FnOnce() -> Fut,
) -> laravel::Result<Json<Value>> {
    let key = key.to_string();
    if key.len() > 160 {
        return Ok(Json(load().await?));
    }
    let version = PublicVersion::query().first().await?.or_abort(500)?.version;
    let value = cache::remember(&format!("cms:v1:{version}:{key}"), 15.seconds(), load).await?;
    Ok(Json(value))
}

pub async fn media(Params(id): Params<i64>) -> laravel::Result<laravel::storage::FileResponse> {
    let value = json!(id);
    let featured = db::exists(Post::query().filter(Post::publicly_visible() & Post::featured_image_id.eq(id)));
    let referenced = db::exists(PostMediaReference::query().filter(
        PostMediaReference::media_value.eq(&value)
            & PostMediaReference::enabled.eq(true)
            & PostMediaReference::post.exists_where(Post::publicly_visible()),
    ));
    let branding = db::exists(Setting::query().filter(
        Setting::is_public.eq(true)
            & Setting::kind.eq("media")
            & Setting::key.is_in(["logo", "favicon"])
            & Setting::value.eq(&value),
    ));
    let file = Media::query()
        .filter(Media::id.eq(id) & (featured | referenced | branding))
        .first()
        .await?
        .or_abort(404)?;
    super::admin_media::file_response(&file.disk, &file.file_path, &file.mime_type, &file.original_name)
}
