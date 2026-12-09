use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct PostRevision {
    pub id: i64,
    pub post_id: i64,
    pub user_id: Option<i64>,
    pub snapshot: Value,
    pub created_at: Timestamp,
}
