use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};

use super::{Media, PostMeta, PostType, Term};
use laravel::time::Timestamp;

#[model]
pub struct Post {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub post_type: String,
    pub title: String,
    pub title_ar: Option<String>,
    pub slug: String,
    pub slug_ar: Option<String>,
    pub excerpt: Option<String>,
    pub excerpt_ar: Option<String>,
    pub content: Option<String>,
    pub content_ar: Option<String>,
    pub featured_image_id: Option<i64>,
    #[default]
    pub status: String,
    #[default]
    pub visibility: String,
    #[default]
    pub sort_order: i32,
    pub author_id: i64,
    pub updated_by: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    #[default]
    #[serde(skip)]
    pub sort_title: String,
    #[belongs_to(foreign_key = "post_type", owner_key = "name")]
    pub kind: BelongsTo<PostType>,
    #[belongs_to(foreign_key = "featured_image_id")]
    pub featured_image: BelongsTo<Option<Media>>,
    #[has_many]
    pub metadata: HasMany<PostMeta>,
    #[belongs_to_many(table = "term_relationships")]
    pub terms: BelongsToMany<Term>,
}

impl Post {
    pub fn publicly_visible() -> laravel::db::Condition {
        use laravel::model::Relation;
        Self::deleted_at.is_null()
            & Self::visibility.eq("public")
            & Self::status.eq("published")
            & Self::published_at.le(laravel::now().timestamp())
            & Self::kind.exists_where(PostType::status.eq(true) & PostType::is_public.eq(true))
    }
}

#[model(table = "cms_sitemap_posts")]
pub struct SitemapPost {
    pub id: i64,
    pub post_type: String,
    pub slug: String,
    pub slug_ar: Option<String>,
}
