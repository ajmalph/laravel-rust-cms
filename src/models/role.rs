use super::{Permission, User};
use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub label: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
}
