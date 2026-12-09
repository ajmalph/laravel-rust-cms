use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, create, row, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    actions::access,
    models::{Media, Post, PostMeta, PostRevision, PostType, Taxonomy, Term, User},
};

#[laravel::query]
pub struct Filters {
    kind: Option<String>,
    status: Option<String>,
    search: Option<String>,
    term: Option<i64>,
    sort: Option<String>,
    #[default = 1]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PostForm {
    #[validate(required, max_length(80))]
    post_type: String,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255))]
    title_ar: Option<String>,
    #[validate(required, max_length(180))]
    slug: String,
    #[validate(max_length(180))]
    slug_ar: Option<String>,
    #[validate(max_length(3000))]
    excerpt: Option<String>,
    #[validate(max_length(3000))]
    excerpt_ar: Option<String>,
    #[validate(max_length(250_000))]
    content: Option<String>,
    #[validate(max_length(250_000))]
    content_ar: Option<String>,
    #[validate(required)]
    status: String,
    #[validate(required)]
    visibility: String,
    published_at: Option<String>,
    parent_id: Option<i64>,
    featured_image_id: Option<i64>,
    #[serde(default)]
    term_ids: Vec<i64>,
    #[serde(default)]
    metadata: BTreeMap<String, Value>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    access::require(actor.id, "posts.view").await?;
    let permissions = access::permissions(actor.id).await?;
    let kind = filters.kind.as_deref().unwrap_or("");
    let status = filters.status.as_deref().unwrap_or("");
    let search = filters.search.as_deref().unwrap_or("");
    let term = filters.term;
    let sort = match filters.sort.as_deref() {
        Some("title") => "title",
        Some("updated") => "updated",
        _ => "manual",
    };
    let page = filters.page.clamp(1, 100_000);
    let mut query = Post::query().filter(if status == "trash" {
        Post::deleted_at.is_not_null()
    } else {
        Post::deleted_at.is_null()
    });
    if !kind.is_empty() {
        query = query.filter(Post::post_type.eq(kind));
    }
    if !matches!(status, "" | "trash") {
        query = query.filter(Post::status.eq(status));
    }
    if let Some(term) = term {
        query = query.filter(Post::terms.exists_where(Term::id.eq(term)));
    }
    if !search.is_empty() {
        query = query.filter(Post::title.contains(search) | Post::title_ar.contains(search));
    }
    query = match sort {
        "manual" => query.order_by(Post::sort_order),
        "title" => query.order_by(Post::sort_title.asc()),
        _ => query,
    };
    let rows = query
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .offset(u64::from(page - 1) * 25)
        .limit(26)
        .get()
        .await?;
    let posts: Vec<_> = rows
        .iter()
        .take(25)
        .map(|post| {
            serde_json::json!({
                "id": post.id, "post_type": post.post_type, "title": post.title,
                "status": post.status, "updated_at": post.updated_at,
            })
        })
        .collect();
    let types = super::admin_post_types::options().await?;
    let filter_terms = taxonomy_terms().await?;
    Ok(inertia::render(
        "Admin/Posts",
        props! {
            posts, types, permissions, kind, status_filter => status, search, page, term, filter_terms, sort, next => rows.len() > 25,
        },
    )
    .encrypt_history(true))
}

pub async fn create(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    access::require(actor.id, "posts.create").await?;
    editor(actor.id, None, filters.kind).await
}

pub async fn edit(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    access::require(actor.id, "posts.view").await?;
    let post = snapshot(id).await?;
    editor(actor.id, Some(post), None).await
}

async fn editor(actor: u64, post: Option<Value>, kind: Option<String>) -> laravel::Result<Page> {
    let preview_html = post
        .as_ref()
        .and_then(|record| record["content"].as_str())
        .map(ammonia::clean);
    let permissions = access::permissions(actor).await?;
    let types = super::admin_post_types::options().await?;
    let terms = taxonomy_terms().await?;
    let media: Vec<_> = if permissions.iter().any(|p| p == "media.manage") {
        Media::query()
            .filter(Media::mime_type.is_in(Media::IMAGE_TYPES))
            .order_by(Media::id.desc())
            .limit(100)
            .get()
            .await?
            .into_iter()
            .map(|image| serde_json::json!({"id": image.id, "original_name": image.original_name}))
            .collect()
    } else {
        Vec::new()
    };
    let revisions: Vec<_> = if let Some(id) = post.as_ref().and_then(|value| value["id"].as_i64()) {
        PostRevision::query()
            .filter(PostRevision::post_id.eq(id))
            .order_by(PostRevision::id.desc())
            .limit(30)
            .get()
            .await?
            .into_iter()
            .map(|revision| {
                serde_json::json!({
                    "id": revision.id, "created_at": revision.created_at,
                    "title": revision.snapshot["title"].as_str(), "status": revision.snapshot["status"].as_str(),
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    Ok(inertia::render(
        "Admin/PostEditor",
        props! { post, types, permissions, kind, terms, media, revisions, preview_html },
    )
    .encrypt_history(true))
}

async fn taxonomy_terms() -> laravel::Result<Vec<Value>> {
    let taxonomies = Taxonomy::query()
        .with((
            Taxonomy::terms.query(|terms| terms.order_by(Term::name).order_by(Term::id)),
            Taxonomy::post_types,
        ))
        .order_by(Taxonomy::label)
        .order_by(Taxonomy::id)
        .get()
        .await?;
    let mut terms = Vec::new();
    for taxonomy in &taxonomies {
        let types: Vec<_> = taxonomy.post_types.iter().map(|kind| &kind.name).collect();
        terms.extend(taxonomy.terms.iter().map(|term| {
            serde_json::json!({
                "id": term.id, "name": term.name, "taxonomy": taxonomy.label, "post_types": types,
            })
        }));
    }
    Ok(terms)
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.create").await?;
    save(actor.id, None, form).await
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.update").await?;
    save(actor.id, Some(id), form).await
}

async fn save(actor: u64, id: Option<i64>, form: PostForm) -> laravel::Result<Redirect> {
    let actor_id = actor as i64;
    let content = form.content.as_deref().map(ammonia::clean);
    let content_ar = form.content_ar.as_deref().map(ammonia::clean);
    if !matches!(
        form.status.as_str(),
        "draft" | "pending_review" | "published" | "scheduled" | "archived"
    ) {
        invalid!(status => "Choose a valid workflow status.");
    }
    if !matches!(form.visibility.as_str(), "public" | "private") {
        invalid!(visibility => "Choose public or private visibility.");
    }
    if !valid_slug(&form.slug) || form.slug_ar.as_deref().is_some_and(|slug| !valid_slug(slug)) {
        invalid!(slug => "Use letters, numbers, or hyphens for slugs.");
    }
    let publication = match form.published_at.as_deref() {
        Some(value) => match value.parse::<laravel::time::Timestamp>() {
            Ok(time) => Some(time),
            Err(_) => invalid!(published_at => "Enter a date and time with a timezone."),
        },
        None if form.status == "scheduled" => invalid!(published_at => "Enter a publication date."),
        None if form.status == "published" => Some(laravel::now().timestamp()),
        None => None,
    };
    if form.status == "scheduled" && publication.is_some_and(|time| time <= laravel::now().timestamp()) {
        invalid!(published_at => "Scheduled publication must be in the future.");
    }
    if form.status == "published" && publication.is_some_and(|time| time > laravel::now().timestamp()) {
        invalid!(published_at => "Use scheduled status for a future publication.");
    }
    let id = db::transaction(async |_| {
        let kind = PostType::query()
            .filter(PostType::name.eq(&form.post_type) & PostType::status.eq(true))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let previous = if let Some(id) = id {
            Some(snapshot(id).await?)
        } else {
            None
        };
        if previous
            .as_ref()
            .is_some_and(|post| post["deleted_at"] != Value::Null || post["post_type"] != form.post_type)
        {
            laravel::abort!(409);
        }
        if matches!(form.status.as_str(), "published" | "scheduled")
            || previous
                .as_ref()
                .is_some_and(|post| matches!(post["status"].as_str(), Some("published" | "scheduled")))
        {
            access::require(actor, "posts.publish").await?;
        }
        if let Some(parent) = form.parent_id
            && (!kind.is_hierarchical || !valid_parent(parent, id, &form.post_type).await?)
        {
            invalid!(parent_id => "Choose a valid parent in this content type.");
        }
        let mut slug_matches = Post::slug.eq(&form.slug) | Post::slug_ar.eq(form.slug.as_str());
        if let Some(slug) = &form.slug_ar {
            slug_matches = slug_matches | Post::slug.eq(slug) | Post::slug_ar.eq(slug.as_str());
        }
        let mut duplicates = Post::query().filter(Post::post_type.eq(&form.post_type) & slug_matches);
        if let Some(id) = id {
            duplicates = duplicates.filter(Post::id.ne(id));
        }
        let duplicate = duplicates.exists().await?;
        if duplicate {
            invalid!(slug => "These slugs are already in use.");
        }
        if let Some(image) = form.featured_image_id {
            let exists = Media::query()
                .filter(Media::id.eq(image) & Media::mime_type.is_in(Media::IMAGE_TYPES))
                .shared_lock()
                .first()
                .await?
                .is_some();
            if !exists {
                invalid!(featured_image_id => "Choose an existing image.");
            }
            let unchanged = previous
                .as_ref()
                .is_some_and(|post| post["featured_image_id"].as_i64() == Some(image));
            if !unchanged {
                access::require(actor, "media.manage").await?;
            }
        }
        let terms: BTreeSet<_> = form.term_ids.iter().copied().collect();
        let matching_terms = Term::query()
            .filter(
                Term::id.is_in(&form.term_ids)
                    & Term::taxonomy.exists_where(Taxonomy::post_types.exists_where(PostType::id.eq(kind.id))),
            )
            .count()
            .await?;
        let invalid_terms = matching_terms as usize != terms.len();
        if invalid_terms {
            invalid!(term_ids => "Choose terms assigned to this content type.");
        }
        let metadata = super::admin_post_types::validate_metadata(&form.post_type, form.metadata).await?;
        let post = if let (Some(id), Some(previous)) = (id, previous) {
            create!(PostRevision {
                post_id: id,
                user_id: actor_id,
                snapshot: previous
            })
            .await?;
            let mut post = Post::find_or_fail(id).await?;
            update!(post {
                title: &form.title,
                title_ar: &form.title_ar,
                slug: &form.slug,
                slug_ar: &form.slug_ar,
                excerpt: &form.excerpt,
                excerpt_ar: &form.excerpt_ar,
                content: &content,
                content_ar: &content_ar,
                status: &form.status,
                visibility: &form.visibility,
                parent_id: form.parent_id,
                published_at: publication,
                featured_image_id: form.featured_image_id,
                updated_by: actor_id
            })
            .await?;
            post
        } else {
            create!(Post {
                post_type: &form.post_type,
                author_id: actor_id,
                title: &form.title,
                title_ar: &form.title_ar,
                slug: &form.slug,
                slug_ar: &form.slug_ar,
                excerpt: &form.excerpt,
                excerpt_ar: &form.excerpt_ar,
                content: &content,
                content_ar: &content_ar,
                status: &form.status,
                visibility: &form.visibility,
                parent_id: form.parent_id,
                published_at: publication,
                featured_image_id: form.featured_image_id,
                updated_by: actor_id
            })
            .await?
        };
        let id = post.id;
        PostMeta::query().filter(PostMeta::post_id.eq(id)).delete().await?;
        if !metadata.is_empty() {
            PostMeta::insert(metadata.into_iter().map(|(key, value)| {
                row!(PostMeta {
                    post_id: id,
                    meta_key: key,
                    meta_value: value,
                })
            }))
            .await?;
        }
        post.terms().sync(&form.term_ids).await?;
        let action = if form.status == "published" {
            "published"
        } else {
            "saved"
        };
        access::audit(actor, action, "posts", id).await?;
        Ok(id)
    })
    .await?;
    Ok(Redirect::to(format!("/admin/posts/{id}")).with("status", "Content saved."))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.delete").await?;
    change_deleted(actor.id, id, true).await?;
    Ok(Redirect::to("/admin/posts").with("status", "Content moved to trash."))
}

pub async fn restore(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.delete").await?;
    change_deleted(actor.id, id, false).await?;
    Ok(Redirect::to(format!("/admin/posts/{id}")).with("status", "Content restored."))
}

pub async fn duplicate(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.view").await?;
    access::require(actor.id, "posts.create").await?;
    let mut post = snapshot(id).await?;
    if post["deleted_at"] != Value::Null {
        laravel::abort!(404);
    }
    let suffix = laravel::now().timestamp().as_nanosecond();
    let slug = format!(
        "{}-copy-{suffix}",
        post["slug"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take(140)
            .collect::<String>()
    );
    post["slug"] = serde_json::json!(slug);
    post["slug_ar"] = Value::Null;
    post["status"] = serde_json::json!("draft");
    post["published_at"] = Value::Null;
    if !access::permissions(actor.id).await?.iter().any(|p| p == "media.manage") {
        post["featured_image_id"] = Value::Null;
    }
    save(actor.id, None, serde_json::from_value(post)?).await
}

pub async fn restore_revision(
    Authenticated(actor): Authenticated<User>,
    Params((post, revision)): Params<(i64, i64)>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.update").await?;
    let snapshot = PostRevision::query()
        .filter(PostRevision::id.eq(revision) & PostRevision::post_id.eq(post))
        .first()
        .await?
        .or_abort(404)?
        .snapshot;
    save(actor.id, Some(post), serde_json::from_value(snapshot)?).await
}

async fn valid_parent(parent: i64, id: Option<i64>, kind: &str) -> laravel::Result<bool> {
    let mut current = Some(parent);
    let mut visited = BTreeSet::new();
    while let Some(candidate) = current {
        if Some(candidate) == id || !visited.insert(candidate) {
            return Ok(false);
        }
        let mut query = Post::query().filter(Post::id.eq(candidate) & Post::post_type.eq(kind));
        if candidate == parent {
            query = query.filter(Post::deleted_at.is_null());
        }
        let Some(post) = query.first().await? else {
            return Ok(false);
        };
        current = post.parent_id;
    }
    Ok(true)
}

async fn lock_post_types(ids: &[i64]) -> laravel::Result<()> {
    PostType::query()
        .filter(PostType::posts.exists_where(Post::id.is_in(ids)))
        .order_by(PostType::id)
        .lock_for_update()
        .get()
        .await?;
    Ok(())
}

async fn change_deleted(actor: u64, id: i64, deleted: bool) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_post_types(&[id]).await?;
        let post = snapshot(id).await?;
        if matches!(post["status"].as_str(), Some("published" | "scheduled")) {
            access::require(actor, "posts.publish").await?;
        }
        let actor_id = actor as i64;
        update!(Post::query().filter(Post::id.eq(id)) {
            deleted_at: deleted.then(|| laravel::now().timestamp()),
            updated_by: actor_id,
        })
        .await?;
        access::audit(actor, if deleted { "deleted" } else { "restored" }, "posts", id).await
    })
    .await
}

async fn snapshot(id: i64) -> laravel::Result<Value> {
    let post = Post::find_or_fail(id).await?;
    let metadata: BTreeMap<_, _> = PostMeta::query()
        .filter(PostMeta::post_id.eq(id))
        .get()
        .await?
        .into_iter()
        .map(|entry| (entry.meta_key, entry.meta_value))
        .collect();
    let mut snapshot = serde_json::to_value(&post)?;
    snapshot["metadata"] = serde_json::to_value(metadata)?;
    snapshot["term_ids"] = serde_json::to_value(post.terms().query().pluck(Term::id).await?)?;
    Ok(snapshot)
}

pub fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.chars().all(|character| {
            character.is_alphanumeric() || character == '-' || ('\u{064b}'..='\u{065f}').contains(&character)
        })
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkAction {
    #[validate(required, min_items(1), max_items(50))]
    ids: Vec<i64>,
    #[validate(required)]
    action: String,
}

pub async fn bulk(
    Authenticated(actor): Authenticated<User>,
    Valid(update): Valid<BulkAction>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.delete").await?;
    let deleted = match update.action.as_str() {
        "delete" => true,
        "restore" => false,
        _ => invalid!(action => "Choose an available bulk action."),
    };
    db::transaction(async |_| {
        lock_post_types(&update.ids).await?;
        for id in update.ids {
            change_deleted(actor.id, id, deleted).await?;
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::back().with("status", "Content updated."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Reorder {
    #[validate(required, min_items(2), max_items(50))]
    ids: Vec<i64>,
}

pub async fn reorder(
    Authenticated(actor): Authenticated<User>,
    Valid(order): Valid<Reorder>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "posts.update").await?;
    let edited_by = actor.id as i64;
    db::transaction(async |_| {
        lock_post_types(&order.ids).await?;
        let posts = Post::query()
            .filter(Post::id.is_in(&order.ids) & Post::deleted_at.is_null())
            .get()
            .await?;
        if posts.len() != order.ids.len() {
            invalid!(ids => "Some content items are unavailable.");
        }
        if posts
            .iter()
            .any(|post| matches!(post.status.as_str(), "published" | "scheduled"))
        {
            access::require(actor.id, "posts.publish").await?;
        }
        let posts: BTreeMap<_, _> = posts.into_iter().map(|post| (post.id, post.updated_at)).collect();
        for (position, id) in order.ids.iter().enumerate() {
            update!(Post::query().filter(Post::id.eq(*id)) {
                sort_order: (position + 1) as i32, updated_by: edited_by, updated_at: posts[id],
            })
            .await?;
        }
        access::audit(actor.id, "reordered", "posts", order.ids[0]).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Content order updated."))
}
