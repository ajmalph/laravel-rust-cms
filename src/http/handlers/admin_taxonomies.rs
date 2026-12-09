use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{FoundOrCreated, Relation, create, update as update_model};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::{
    actions::access,
    models::{Post, PostType, Taxonomy, Term, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct TaxonomyForm {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, max_length(150))]
    label: String,
    #[validate(max_length(150))]
    label_ar: Option<String>,
    #[serde(default)]
    is_hierarchical: bool,
    #[serde(default)]
    post_types: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TermForm {
    #[validate(required, max_length(150))]
    name: String,
    #[validate(max_length(150))]
    name_ar: Option<String>,
    #[validate(required, max_length(150))]
    slug: String,
    #[validate(max_length(150))]
    slug_ar: Option<String>,
    parent_id: Option<i64>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    access::require(actor.id, "taxonomies.manage").await?;
    let permissions = access::permissions(actor.id).await?;
    let types = super::admin_post_types::options().await?;
    let taxonomies: Vec<_> = Taxonomy::query()
        .with((
            Taxonomy::terms.query(|terms| terms.order_by(Term::name).order_by(Term::id)),
            Taxonomy::post_types,
        ))
        .order_by(Taxonomy::name)
        .get()
        .await?
        .into_iter()
        .map(|taxonomy| {
            json!({
                "id": taxonomy.id, "name": taxonomy.name, "label": taxonomy.label, "label_ar": taxonomy.label_ar,
                "is_hierarchical": taxonomy.is_hierarchical, "terms": &*taxonomy.terms,
                "post_types": taxonomy.post_types.iter().map(|kind| &kind.name).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(inertia::render("Admin/Taxonomies", props! { taxonomies, types, permissions }).encrypt_history(true))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<TaxonomyForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "taxonomies.manage").await?;
    if !super::admin_posts::valid_slug(&form.name) {
        invalid!(name => "Use letters, numbers, or hyphens.");
    }
    db::transaction(async |_| {
        let FoundOrCreated::Created(taxonomy) = Taxonomy::first_or_create(
            Taxonomy::name.eq(&form.name),
            create!(Taxonomy {
                name: &form.name,
                label: &form.label,
                label_ar: &form.label_ar,
                is_hierarchical: form.is_hierarchical
            }),
        )
        .found_or_created()
        .await?
        else {
            invalid!(name => "That taxonomy already exists.");
        };
        let id = taxonomy.id;
        let types = PostType::query()
            .filter(PostType::name.is_in(&form.post_types))
            .pluck(PostType::id)
            .await?;
        taxonomy.post_types().sync(&types).await?;
        access::audit(actor.id, "created", "taxonomies", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Taxonomy created."))
}

pub async fn store_term(
    Authenticated(actor): Authenticated<User>,
    Params(taxonomy): Params<i64>,
    Valid(form): Valid<TermForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "taxonomies.manage").await?;
    if !super::admin_posts::valid_slug(&form.slug)
        || form
            .slug_ar
            .as_deref()
            .is_some_and(|slug| !super::admin_posts::valid_slug(slug))
    {
        invalid!(slug => "Use letters, numbers, or hyphens.");
    }
    db::transaction(async |_| {
        let hierarchy = Taxonomy::query()
            .filter(Taxonomy::id.eq(taxonomy))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?
            .is_hierarchical;
        if let Some(parent) = form.parent_id {
            let valid = hierarchy
                && Term::query()
                    .filter(Term::id.eq(parent) & Term::taxonomy_id.eq(taxonomy))
                    .exists()
                    .await?;
            if !valid {
                invalid!(parent_id => "Choose a parent in this taxonomy.");
            }
        }
        let mut slug_matches = Term::slug.eq(&form.slug);
        if let Some(slug_ar) = &form.slug_ar {
            slug_matches |= Term::slug_ar.eq(slug_ar.as_str());
        }
        if Term::query()
            .filter(Term::taxonomy_id.eq(taxonomy) & slug_matches)
            .exists()
            .await?
        {
            invalid!(slug => "That term slug already exists.");
        }
        create!(Term {
            taxonomy_id: taxonomy,
            name: &form.name,
            name_ar: &form.name_ar,
            slug: &form.slug,
            slug_ar: &form.slug_ar,
            parent_id: form.parent_id
        })
        .await?;
        access::audit(actor.id, "created term", "taxonomies", taxonomy).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Term added."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<TaxonomyForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "taxonomies.manage").await?;
    db::transaction(async |_| {
        PostType::query().order_by(PostType::id).lock_for_update().get().await?;
        let mut taxonomy = Taxonomy::query()
            .filter(Taxonomy::id.eq(id) & Taxonomy::name.eq(&form.name))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let has_nested = Term::query()
            .filter(Term::taxonomy_id.eq(id) & Term::parent_id.is_not_null())
            .exists()
            .await?;
        if !form.is_hierarchical && has_nested {
            invalid!(is_hierarchical => "Move child terms to the root before disabling hierarchy.");
        }
        let unlink_used = Post::query()
            .filter(Post::post_type.is_not_in(&form.post_types) & Post::terms.exists_where(Term::taxonomy_id.eq(id)))
            .exists()
            .await?;
        if unlink_used {
            invalid!(post_types => "Remove assigned terms from content before unlinking its type.");
        }
        update_model!(taxonomy {
            label: &form.label,
            label_ar: &form.label_ar,
            is_hierarchical: form.is_hierarchical,
        })
        .await?;
        let types = PostType::query()
            .filter(PostType::name.is_in(&form.post_types))
            .pluck(PostType::id)
            .await?;
        taxonomy.post_types().sync(&types).await?;
        access::audit(actor.id, "updated", "taxonomies", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Taxonomy updated."))
}

pub async fn update_term(
    Authenticated(actor): Authenticated<User>,
    Params((taxonomy, id)): Params<(i64, i64)>,
    Valid(form): Valid<TermForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "taxonomies.manage").await?;
    if !super::admin_posts::valid_slug(&form.slug)
        || form
            .slug_ar
            .as_deref()
            .is_some_and(|slug| !super::admin_posts::valid_slug(slug))
    {
        invalid!(slug => "Use letters, numbers, or hyphens.");
    }
    db::transaction(async |_| {
        let hierarchy = Taxonomy::query()
            .filter(Taxonomy::id.eq(taxonomy))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?
            .is_hierarchical;
        if let Some(parent) = form.parent_id {
            let invalid_parent = !valid_term_parent(taxonomy, id, parent).await?;
            if !hierarchy || invalid_parent {
                invalid!(parent_id => "Choose a parent in this taxonomy without creating a loop.");
            }
        }
        let mut slug_matches = Term::slug.eq(&form.slug);
        if let Some(slug_ar) = &form.slug_ar {
            slug_matches |= Term::slug_ar.eq(slug_ar.as_str());
        }
        if Term::query()
            .filter(Term::taxonomy_id.eq(taxonomy) & Term::id.ne(id) & slug_matches)
            .exists()
            .await?
        {
            invalid!(slug => "That term slug already exists.");
        }
        let mut term = Term::query()
            .filter(Term::id.eq(id) & Term::taxonomy_id.eq(taxonomy))
            .first()
            .await?
            .or_abort(404)?;
        update_model!(term {
            name: &form.name,
            name_ar: &form.name_ar,
            slug: &form.slug,
            slug_ar: &form.slug_ar,
            parent_id: form.parent_id
        })
        .await?;
        access::audit(actor.id, "updated term", "taxonomies", taxonomy).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Term updated."))
}

async fn valid_term_parent(taxonomy: i64, id: i64, parent: i64) -> laravel::Result<bool> {
    let mut current = Some(parent);
    let mut visited = std::collections::BTreeSet::new();
    while let Some(candidate) = current {
        if candidate == id || !visited.insert(candidate) {
            return Ok(false);
        }
        let Some(term) = Term::query()
            .filter(Term::taxonomy_id.eq(taxonomy) & Term::id.eq(candidate))
            .first()
            .await?
        else {
            return Ok(false);
        };
        current = term.parent_id;
    }
    Ok(true)
}
