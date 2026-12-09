use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use crate::models::{Role, User};

/// Provision the first CMS super administrator.
#[command("cms:admin")]
async fn create_admin(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Name").required(true).await?;
    let email = console
        .ask("Email")
        .required(true)
        .validate(|email: &String| {
            let valid = email.len() <= 255
                && email
                    .split_once('@')
                    .is_some_and(|(local, host)| !local.is_empty() && host.contains('.') && !host.contains('@'))
                && !email.contains(char::is_whitespace);
            valid.then_some(()).ok_or("Enter a valid email address.")
        })
        .await?
        .to_lowercase();
    let password = console
        .password("Password")
        .required(true)
        .validate(|password: &String| {
            (password.chars().count() >= 12 && password.len() <= 72)
                .then_some(())
                .ok_or("Use at least 12 characters and at most 72 bytes.")
        })
        .await?;

    let created = db::transaction(async |_| {
        let Some(role) = Role::query()
            .filter(Role::name.eq("super-administrator"))
            .lock_for_update()
            .first()
            .await?
        else {
            return Err(laravel::Error::msg(
                "Super administrator role is missing. Run the CMS migrations first.",
            ));
        };
        if role.users().count().await? > 0 {
            return Ok(false);
        }

        let user = create!(User {
            name: &name,
            email: &email,
            password: &password
        })
        .await?;
        user.roles().attach(&role).await?;
        Ok(true)
    })
    .await?;

    if created {
        console.success("Super administrator created.");
    } else {
        console.line("A super administrator has already been provisioned.");
    }
    Ok(())
}
