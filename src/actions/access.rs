use laravel::db;
use laravel::model::{Relation, create};

use crate::models::{ActivityLog, Permission, Role, User};

const SUPER_ADMINISTRATOR: &str = "super-administrator";

pub async fn permissions(user: u64) -> laravel::Result<Vec<String>> {
    let active = User::id.eq(user) & User::status.eq("active") & User::deleted_at.is_null();
    let direct = Permission::users.exists_where(active.clone());
    let through_role = Permission::roles.exists_where(Role::users.exists_where(active.clone()));
    let super_administrator =
        db::exists(db::table("users").filter(active & User::roles.exists_where(Role::name.eq(SUPER_ADMINISTRATOR))));
    Permission::query()
        .filter(direct | through_role | super_administrator)
        .order_by(Permission::name)
        .pluck(Permission::name)
        .await
}

pub async fn require(user: u64, permission: &str) -> laravel::Result<()> {
    if !permissions(user).await?.iter().any(|name| name == permission) {
        laravel::abort!(403);
    }

    Ok(())
}

pub async fn is_super(user: i64) -> laravel::Result<bool> {
    let Ok(user) = u64::try_from(user) else {
        return Ok(false);
    };
    Role::query()
        .filter(Role::name.eq(SUPER_ADMINISTRATOR) & Role::users.exists_where(User::id.eq(user)))
        .exists()
        .await
}

pub async fn lock_assignments() -> laravel::Result<()> {
    Role::query()
        .filter(Role::name.eq(SUPER_ADMINISTRATOR))
        .lock_for_update()
        .first()
        .await?;
    Ok(())
}

pub async fn audit(actor: u64, action: &str, module: &str, subject: i64) -> laravel::Result<()> {
    create!(ActivityLog {
        user_id: actor,
        action: action,
        module: module,
        subject_type: module,
        subject_id: subject,
        description: action,
    })
    .await?;
    Ok(())
}
