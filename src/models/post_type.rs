use super::{Post, PostTypeField};
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct PostType {
    pub id: i64,
    pub name: String,
    pub label: String,
    pub label_ar: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    #[default]
    pub is_hierarchical: bool,
    #[default]
    pub is_public: bool,
    #[default]
    pub show_in_menu: bool,
    #[default]
    pub supports: Value,
    #[default]
    pub status: bool,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many(foreign_key = "post_type", local_key = "name")]
    pub posts: HasMany<Post>,
    #[has_many]
    pub fields: HasMany<PostTypeField>,
}
