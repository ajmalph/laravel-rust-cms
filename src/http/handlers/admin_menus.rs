use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{Relation, create, update as update_model};
use laravel::prelude::*;
use laravel::validation::invalid;
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    actions::access,
    models::{Menu, MenuItem, MenuWriteLock, Post, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct MenuForm {
    #[validate(required, max_length(150))]
    name: String,
    #[validate(max_length(150))]
    name_ar: Option<String>,
    #[validate(required, max_length(80))]
    slug: String,
    #[validate(required, max_length(80))]
    location: String,
    #[serde(default)]
    status: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ItemForm {
    #[validate(required, max_length(150))]
    title: String,
    #[validate(max_length(150))]
    title_ar: Option<String>,
    #[validate(required)]
    link_type: String,
    post_id: Option<i64>,
    parent_id: Option<i64>,
    #[validate(max_length(2048))]
    url: Option<String>,
    #[validate(max_length(2048))]
    url_ar: Option<String>,
    #[validate(required)]
    target: String,
    #[validate(max_length(80))]
    icon: Option<String>,
    #[validate(max_length(150))]
    css_class: Option<String>,
    #[serde(default)]
    status: bool,
    #[serde(default)]
    sort_order: i32,
    #[validate(min_value(0))]
    position: Option<i32>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    access::require(actor.id, "menus.manage").await?;
    let permissions = access::permissions(actor.id).await?;
    let menus = Menu::query()
        .with(Menu::items.query(|items| items.order_by(MenuItem::sort_order).order_by(MenuItem::id)))
        .order_by(Menu::id)
        .get()
        .await?;
    let depth = laravel::config().section::<crate::config::cms::Cms>().menu_depth();
    Ok(inertia::render("Admin/Menus", props! { menus, permissions, depth }).encrypt_history(true))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<MenuForm>,
) -> laravel::Result<Redirect> {
    upsert(actor.id, None, form).await
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<MenuForm>,
) -> laravel::Result<Redirect> {
    upsert(actor.id, Some(id), form).await
}

async fn upsert(actor: u64, id: Option<i64>, form: MenuForm) -> laravel::Result<Redirect> {
    access::require(actor, "menus.manage").await?;
    if !super::admin_posts::valid_slug(&form.slug) || !super::admin_posts::valid_slug(&form.location) {
        invalid!(slug => "Use letters, numbers, or hyphens for slugs and locations.");
    }
    db::transaction(async |_| {
        MenuWriteLock::query()
            .filter(MenuWriteLock::id.eq(1))
            .lock_for_update()
            .first()
            .await?
            .or_abort(500)?;
        let mut conflict = Menu::slug.eq(&form.slug);
        if form.status {
            conflict |= Menu::status.eq(true) & Menu::location.eq(&form.location);
        }
        if let Some(id) = id {
            conflict &= Menu::id.ne(id);
        }
        if Menu::query().filter(conflict).exists().await? {
            invalid!(slug => "Use a unique slug and one active menu per location.");
        }
        let id = if let Some(id) = id {
            let mut menu = Menu::find_or_fail(id).await?;
            update_model!(menu {
                name: &form.name,
                name_ar: &form.name_ar,
                slug: &form.slug,
                location: &form.location,
                status: form.status,
            })
            .await?;
            menu.id
        } else {
            create!(Menu {
                name: &form.name,
                name_ar: &form.name_ar,
                slug: &form.slug,
                location: &form.location,
                status: form.status,
            })
            .await?
            .id
        };
        access::audit(actor, "saved", "menus", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Menu saved."))
}

pub async fn store_item(
    Authenticated(actor): Authenticated<User>,
    Params(menu): Params<i64>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    save_item(actor.id, menu, None, form).await
}

pub async fn update_item(
    Authenticated(actor): Authenticated<User>,
    Params((menu, id)): Params<(i64, i64)>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    save_item(actor.id, menu, Some(id), form).await
}

async fn save_item(actor: u64, menu: i64, id: Option<i64>, form: ItemForm) -> laravel::Result<Redirect> {
    access::require(actor, "menus.manage").await?;
    if !matches!(form.target.as_str(), "_self" | "_blank") {
        invalid!(target => "Choose an available link target.");
    }
    match form.link_type.as_str() {
        "post" if form.post_id.is_some() && form.url.is_none() && form.url_ar.is_none() => {}
        "custom" | "external"
            if form.post_id.is_none()
                && form.url.as_deref().is_some_and(|url| valid_link(url, &form.link_type))
                && form
                    .url_ar
                    .as_deref()
                    .is_none_or(|url| valid_link(url, &form.link_type)) => {}
        _ => invalid!(url => "Enter a valid link or select a content item."),
    }
    let depth = laravel::config().section::<crate::config::cms::Cms>().menu_depth();
    db::transaction(async |_| {
        Menu::query().filter(Menu::id.eq(menu)).lock_for_update().first().await?.or_abort(404)?;
        if let Some(post) = form.post_id {
            Post::query().filter(Post::id.eq(post) & Post::deleted_at.is_null()).first().await?.or_abort(404)?;
        }
        if let Some(parent) = form.parent_id {
            let items = MenuItem::query().filter(MenuItem::menu_id.eq(menu)).get().await?;
            let invalid_parent = !valid_parent(&items, parent, id, depth as usize);
            if invalid_parent { invalid!(parent_id => format!("Choose a parent in this menu without creating a loop or exceeding {depth} levels.")); }
        }
        if let Some(id) = id {
            let mut item = MenuItem::query().filter(MenuItem::id.eq(id) & MenuItem::menu_id.eq(menu))
                .first().await?.or_abort(404)?;
            update_model!(item { title: &form.title, title_ar: &form.title_ar, link_type: &form.link_type,
                post_id: form.post_id, parent_id: form.parent_id, url: &form.url, url_ar: &form.url_ar,
                target: &form.target, status: form.status, icon: &form.icon, css_class: &form.css_class,
                sort_order: form.sort_order }).await?;
            if let Some(position) = form.position {
                let parent_filter = form.parent_id.map_or_else(|| MenuItem::parent_id.is_null(), |parent| MenuItem::parent_id.eq(parent));
                let mut siblings = MenuItem::query().filter(MenuItem::menu_id.eq(menu) & MenuItem::id.ne(id) & parent_filter)
                    .order_by(MenuItem::sort_order).order_by(MenuItem::id).get().await?;
                siblings.insert((position as usize).min(siblings.len()), item);
                for (position, sibling) in siblings.into_iter().enumerate() {
                    let sort_order = (position + 1) as i32;
                    if sibling.sort_order != sort_order {
                        update_model!(MenuItem::query().filter(MenuItem::id.eq(sibling.id)) {
                            sort_order: sort_order, updated_at: sibling.updated_at,
                        }).await?;
                    }
                }

            }
        } else {
            create!(MenuItem { menu_id: menu, title: &form.title, title_ar: &form.title_ar, link_type: &form.link_type,
                post_id: form.post_id, parent_id: form.parent_id, url: &form.url, url_ar: &form.url_ar,
                target: &form.target, status: form.status, icon: &form.icon, css_class: &form.css_class,
                sort_order: form.sort_order }).await?;

        }
        access::audit(actor, "saved item", "menus", menu).await
    }).await?;
    Ok(Redirect::back().with("status", "Menu item saved."))
}

pub async fn destroy_item(
    Authenticated(actor): Authenticated<User>,
    Params((menu, id)): Params<(i64, i64)>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "menus.manage").await?;
    db::transaction(async |_| {
        Menu::query()
            .filter(Menu::id.eq(menu))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if MenuItem::query()
            .filter(MenuItem::id.eq(id) & MenuItem::menu_id.eq(menu))
            .delete()
            .await?
            == 0
        {
            laravel::abort!(404);
        }
        access::audit(actor.id, "deleted item", "menus", menu).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Menu item removed."))
}

fn valid_parent(items: &[MenuItem], parent: i64, id: Option<i64>, max_depth: usize) -> bool {
    let parents: BTreeMap<_, _> = items.iter().map(|item| (item.id, item.parent_id)).collect();
    let mut ancestors = BTreeSet::new();
    let mut current = Some(parent);
    while let Some(parent) = current {
        if Some(parent) == id || !ancestors.insert(parent) || ancestors.len() >= max_depth {
            return false;
        }
        let Some(&next) = parents.get(&parent) else {
            return false;
        };
        current = next;
    }

    let Some(id) = id else {
        return true;
    };
    let mut children: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for item in items {
        if let Some(parent) = item.parent_id {
            children.entry(parent).or_default().push(item.id);
        }
    }
    let mut pending = vec![(id, ancestors.len() + 1)];
    let mut visited = BTreeSet::new();
    while let Some((item, depth)) = pending.pop() {
        if depth > max_depth || !visited.insert(item) {
            return false;
        }
        if let Some(children) = children.get(&item) {
            pending.extend(children.iter().map(|&child| (child, depth + 1)));
        }
    }
    true
}

fn valid_link(url: &str, link_type: &str) -> bool {
    if url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') {
        return false;
    }
    if link_type == "custom" && (url.starts_with('#') || (url.starts_with('/') && !url.starts_with("//"))) {
        return true;
    }
    url.split_once("://").is_some_and(|(scheme, rest)| {
        matches!(scheme, "http" | "https")
            && rest
                .split(['/', '?', '#'])
                .next()
                .is_some_and(|host| !host.is_empty() && !host.contains('@'))
    })
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    access::require(actor.id, "menus.manage").await?;
    db::transaction(async |_| {
        if Menu::query().filter(Menu::id.eq(id)).delete().await? == 0 {
            laravel::abort!(404);
        }
        access::audit(actor.id, "deleted", "menus", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Menu deleted."))
}
