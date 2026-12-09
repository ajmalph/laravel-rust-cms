use super::{Role, User};
use laravel::model::{BelongsToMany, model};

#[model]
pub struct Permission {
    pub id: u64,
    pub name: String,
    pub label: String,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}
