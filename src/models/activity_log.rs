use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct ActivityLog {
    pub id: u64,
    pub user_id: Option<u64>,
    pub action: String,
    pub module: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<i64>,
    pub description: String,
    #[serde(skip)]
    pub ip_address: Option<std::net::IpAddr>,
    #[serde(skip)]
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
