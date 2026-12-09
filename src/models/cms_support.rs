use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "cms_public_version")]
pub struct PublicVersion {
    pub singleton: bool,
    #[key]
    pub version: i64,
}

#[model(table = "cms_menu_write_lock")]
pub struct MenuWriteLock {
    pub id: i64,
}

#[model(table = "sessions")]
pub struct Session {
    pub id: String,
    pub user_id: Option<i64>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    #[serde(skip)]
    pub payload: String,
    pub last_activity: Timestamp,
}
