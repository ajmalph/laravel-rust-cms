use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model(table = "postmeta")]
pub struct PostMeta {
    pub id: i64,
    pub post_id: i64,
    pub meta_key: String,
    pub meta_value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
