use super::{Post, Taxonomy};
use laravel::model::{BelongsTo, BelongsToMany, model};

#[model]
pub struct Term {
    pub id: i64,
    pub taxonomy_id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub name_ar: Option<String>,
    pub slug: String,
    pub slug_ar: Option<String>,
    #[belongs_to]
    pub taxonomy: BelongsTo<Taxonomy>,
    #[belongs_to_many(table = "term_relationships")]
    pub posts: BelongsToMany<Post>,
}
