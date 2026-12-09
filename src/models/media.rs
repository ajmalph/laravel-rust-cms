use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "media")]
pub struct Media {
    pub id: i64,
    pub original_name: String,
    pub file_name: String,
    pub file_path: String,
    pub disk: String,
    pub mime_type: String,
    pub file_size: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub alt_text: Option<String>,
    pub alt_text_ar: Option<String>,
    pub uploaded_by: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Media {
    pub const IMAGE_TYPES: [&str; 4] = ["image/jpeg", "image/png", "image/webp", "image/gif"];
}

#[model(table = "cms_post_media_references")]
pub struct PostMediaReference {
    pub id: i64,
    pub post_id: i64,
    pub meta_key: String,
    pub media_value: serde_json::Value,
    pub enabled: bool,
    #[belongs_to]
    pub post: laravel::model::BelongsTo<super::Post>,
}

#[model(table = "cms_revision_media_references")]
pub struct RevisionMediaReference {
    pub id: i64,
    pub media_value: serde_json::Value,
}
