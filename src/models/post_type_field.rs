use laravel::model::model;
use serde_json::Value;

#[model]
pub struct PostTypeField {
    pub id: i64,
    pub post_type_id: i64,
    pub field_key: String,
    pub label: String,
    pub label_ar: Option<String>,
    pub field_type: String,
    #[default]
    pub validation_rules: Value,
    pub default_value: Option<Value>,
    #[default]
    pub options: Value,
    #[default]
    pub is_required: bool,
    #[default]
    pub is_translatable: bool,
    #[default]
    pub sort_order: i32,
    #[default]
    pub status: bool,
}
