use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::row;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::Value;

use crate::{
    actions::access,
    models::{Media, Setting, User},
};

#[laravel::input]
#[validate(authenticated)]
pub struct SettingForm {
    #[validate(required, max_length(80))]
    group: String,
    #[validate(required, max_length(80))]
    key: String,
    #[validate(required, max_length(16000))]
    value: String,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    access::require(actor.id, "settings.manage").await?;
    let permissions = access::permissions(actor.id).await?;
    let settings = Setting::query()
        .order_by(Setting::group)
        .order_by(Setting::key)
        .get()
        .await?;
    Ok(inertia::render("Admin/Settings", props! { settings, permissions }).encrypt_history(true))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<SettingForm>,
) -> laravel::Result<Redirect> {
    access::require(actor.id, "settings.manage").await?;
    let Ok(value) = serde_json::from_str::<Value>(&form.value) else {
        invalid!(value => "Enter a valid JSON value.");
    };
    let kind = match (form.group.as_str(), form.key.as_str()) {
        ("website", "name" | "footer") if value.is_string() => "string",
        ("website", "language") if matches!(value.as_str(), Some("en" | "ar")) => "string",
        ("website", "logo" | "favicon") if value.as_i64().is_some() => "media",
        ("website", "maintenance") if value.is_boolean() => "boolean",
        ("website", "contact" | "social" | "seo") if value.is_object() => "object",
        ("internal", "analytics")
            if value.as_object().is_some_and(|settings| {
                settings.iter().all(|(key, value)| match key.as_str() {
                    "enabled" => value.is_boolean(),
                    "provider" | "measurement_id" => value.as_str().is_some_and(|text| text.len() <= 120),
                    _ => false,
                })
            }) =>
        {
            "object"
        }
        _ => invalid!(key => "Choose a supported setting and enter the associated value type."),
    };
    // Publication is allowlisted separately so nested free-form settings stay private.
    let public =
        form.group == "website" && matches!(form.key.as_str(), "name" | "footer" | "language" | "logo" | "favicon");
    let actor_id = actor.id;
    db::transaction(async |_| {
        if kind == "media" {
            let Some(media_id) = value.as_i64() else {
                invalid!(value => "Choose an image from the media library.");
            };
            let image = Media::query()
                .filter(Media::id.eq(media_id) & Media::mime_type.is_in(Media::IMAGE_TYPES))
                .shared_lock()
                .first()
                .await?
                .is_some();
            if !image {
                invalid!(value => "Choose an image from the media library.");
            }
        }
        Setting::upsert(
            row!([Setting {
                group: &form.group,
                key: &form.key,
                value: &value,
                kind: kind,
                is_public: public
            }]),
            [Setting::group, Setting::key],
            (Setting::value, Setting::kind, Setting::is_public),
        )
        .await?;
        let setting = Setting::query()
            .filter(Setting::group.eq(&form.group) & Setting::key.eq(&form.key))
            .first()
            .await?
            .or_abort(500)?;
        access::audit(actor_id, "saved", "settings", setting.id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Setting saved."))
}
