use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Setting {
    pub id: i64,
    pub group: String,
    pub key: String,
    pub value: Value,
    #[column("type")]
    #[serde(rename = "type")]
    pub kind: String,
    #[default]
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
