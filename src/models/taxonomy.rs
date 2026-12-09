use laravel::model::{BelongsToMany, HasMany, model};

use super::{PostType, Term};

#[model]
pub struct Taxonomy {
    pub id: i64,
    pub name: String,
    pub label: String,
    pub label_ar: Option<String>,
    #[default]
    pub is_hierarchical: bool,
    #[has_many]
    pub terms: HasMany<Term>,
    #[belongs_to_many(table = "post_type_taxonomy")]
    pub post_types: BelongsToMany<PostType>,
}
