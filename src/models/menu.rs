use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

#[model]
pub struct Menu {
    pub id: i64,
    pub name: String,
    pub name_ar: Option<String>,
    pub slug: String,
    pub location: String,
    #[default]
    pub status: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub items: HasMany<MenuItem>,
}

#[model]
pub struct MenuItem {
    pub id: i64,
    pub menu_id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub title_ar: Option<String>,
    pub link_type: String,
    pub post_id: Option<i64>,
    pub url: Option<String>,
    pub url_ar: Option<String>,
    #[default]
    pub target: String,
    pub icon: Option<String>,
    pub css_class: Option<String>,
    #[default]
    pub sort_order: i32,
    #[default]
    pub status: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
