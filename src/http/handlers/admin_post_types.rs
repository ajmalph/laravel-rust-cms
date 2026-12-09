use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{FoundOrCreated, Relation, create, update as update_model};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::{
    actions::access,
    models::{Media, Post, PostType, PostTypeField, User},
};

#[derive(Deserialize, Serialize)]
struct Field {
    field_key: String,
    label: String,
    label_ar: Option<String>,
    field_type: String,
    #[serde(default)]
    is_required: bool,
    #[serde(default)]
    is_translatable: bool,
    default_value: Option<Value>,
    #[serde(default)]
    options: Vec<Value>,
    #[serde(default)]
    validation_rules: FieldRules,
}

#[derive(Default, Deserialize, Serialize)]
struct FieldRules {
    max_length: Option<usize>,
    min: Option<f64>,
    max: Option<f64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TypeForm {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, max_length(120))]
    label: String,
    #[validate(max_length(120))]
    label_ar: Option<String>,
    #[serde(default)]
    is_hierarchical: bool,
    #[serde(default)]
    is_public: bool,
    #[serde(default)]
    show_in_menu: bool,
    fields: Option<String>,
    status: Option<bool>,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(max_length(80))]
    icon: Option<String>,
    #[serde(default)]
    sort_order: i32,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    access::require(actor.id, "post_types.manage").await?;
    let permissions = access::permissions(actor.id).await?;
    let types = load_types(true).await?;
    Ok(inertia::render("Admin/PostTypes", props! { types, permissions }).encrypt_history(true))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<TypeForm>,
) -> laravel::Result<Redirect> {
    save(actor.id, None, form).await
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<TypeForm>,
) -> laravel::Result<Redirect> {
    save(actor.id, Some(id), form).await
}

async fn save(actor: u64, id: Option<i64>, form: TypeForm) -> laravel::Result<Redirect> {
    access::require(actor, "post_types.manage").await?;
    let fields = match form.fields.as_deref() {
        Some(input) => match serde_json::from_str::<Vec<Field>>(input) {
            Ok(fields) => fields,
            Err(_) => invalid!(fields => "Enter a valid JSON array of field definitions."),
        },
        None => Vec::new(),
    };
    if !key_is_valid(&form.name) {
        invalid!(name => "Use lowercase letters, numbers, and underscores.");
    }
    let mut keys = std::collections::BTreeSet::new();
    for field in &fields {
        if field.field_key.starts_with("seo_")
            || field.field_key.ends_with("_ar")
            || !key_is_valid(&field.field_key)
            || field.label.trim().is_empty()
            || field.label.len() > 120
            || field.label_ar.as_ref().is_some_and(|label| label.len() > 120)
            || !keys.insert(&field.field_key)
            || !matches!(
                field.field_type.as_str(),
                "string" | "number" | "boolean" | "date" | "array" | "object" | "media" | "url" | "rich_text"
            )
        {
            invalid!(fields => "Use unique field keys, labels, and supported field types.");
        }
    }
    if fields.len() > 60 {
        invalid!(fields => "Use no more than 60 fields per type.");
    }

    let status = form.status.unwrap_or(true);
    db::transaction(async |_| {
        let id = if let Some(id) = id {
            let mut post_type = PostType::query()
                .filter(PostType::id.eq(id) & PostType::name.eq(&form.name))
                .lock_for_update()
                .first()
                .await?
                .or_abort(404)?;
            if !form.is_hierarchical
                && Post::query()
                    .filter(Post::post_type.eq(&form.name) & Post::parent_id.is_not_null())
                    .exists()
                    .await?
            {
                invalid!(is_hierarchical => "Remove parent relationships before disabling hierarchy.");
            }
            update_model!(post_type {
                label: &form.label,
                label_ar: &form.label_ar,
                description: &form.description,
                icon: &form.icon,
                is_hierarchical: form.is_hierarchical,
                is_public: form.is_public,
                show_in_menu: form.show_in_menu,
                sort_order: form.sort_order,
                status: status
            })
            .await?;
            post_type.id
        } else {
            let FoundOrCreated::Created(post_type) = PostType::first_or_create(
                PostType::name.eq(&form.name),
                create!(PostType {
                    name: &form.name,
                    label: &form.label,
                    label_ar: &form.label_ar,
                    description: &form.description,
                    icon: &form.icon,
                    is_hierarchical: form.is_hierarchical,
                    is_public: form.is_public,
                    show_in_menu: form.show_in_menu,
                    sort_order: form.sort_order,
                    status: status
                }),
            )
            .found_or_created()
            .await?
            else {
                invalid!(name => "That content type already exists.");
            };
            post_type.id
        };
        for field in &fields {
            if let Some(default) = &field.default_value {
                validate_value(field, default).await?;
            }
        }
        let mut stored: BTreeMap<_, _> = PostTypeField::query()
            .filter(PostTypeField::post_type_id.eq(id))
            .get()
            .await?
            .into_iter()
            .map(|field| (field.field_key.clone(), field))
            .collect();
        for (position, field) in fields.iter().enumerate() {
            let validation_rules = serde_json::to_value(&field.validation_rules)?;
            let options = serde_json::to_value(&field.options)?;
            let sort_order = (position + 1) as i32;
            if let Some(mut existing) = stored.remove(&field.field_key) {
                if existing.field_type == field.field_type && existing.is_translatable == field.is_translatable {
                    update_model!(existing {
                        label: &field.label,
                        label_ar: &field.label_ar,
                        is_required: field.is_required,
                        default_value: &field.default_value,
                        options: options,
                        validation_rules: validation_rules,
                        sort_order: sort_order,
                    })
                    .await?;
                }
            } else {
                create!(PostTypeField {
                    post_type_id: id,
                    field_key: &field.field_key,
                    label: &field.label,
                    label_ar: &field.label_ar,
                    field_type: &field.field_type,
                    is_required: field.is_required,
                    is_translatable: field.is_translatable,
                    default_value: &field.default_value,
                    options: options,
                    validation_rules: validation_rules,
                    sort_order: sort_order,
                })
                .await?;
            }
        }
        access::audit(actor, "saved", "post_types", id).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Content type saved."))
}

pub async fn options() -> laravel::Result<Value> {
    load_types(false).await
}

async fn load_types(include_disabled: bool) -> laravel::Result<Value> {
    let mut query = PostType::query().with(PostType::fields.query(|fields| {
        fields
            .filter(PostTypeField::status.eq(true))
            .order_by(PostTypeField::sort_order)
            .order_by(PostTypeField::id)
    }));
    if !include_disabled {
        query = query.filter(PostType::status.eq(true));
    }
    Ok(serde_json::to_value(
        query
            .order_by(PostType::sort_order)
            .order_by(PostType::id)
            .get()
            .await?,
    )?)
}

pub async fn validate_metadata(
    kind: &str,
    mut input: BTreeMap<String, Value>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let kind = PostType::query()
        .filter(PostType::name.eq(kind))
        .first()
        .await?
        .or_abort(404)?;
    let configured = kind.fields().filter(PostTypeField::status.eq(true)).get().await?;
    let fields: Vec<Field> = serde_json::from_value(serde_json::to_value(configured)?)?;
    let mut result = BTreeMap::new();
    for field in &fields {
        let value = input.remove(&field.field_key).filter(|value| !value.is_null());
        if let Some(value) = value.or_else(|| field.default_value.clone()) {
            validate_value(field, &value).await?;
            result.insert(field.field_key.clone(), clean_value(field, value));
        } else if field.is_required {
            invalid!(metadata => format!("{} is required.", field.label));
        }
        if field.is_translatable {
            let translated = format!("{}_ar", field.field_key);
            if let Some(value) = input.remove(&translated).filter(|value| !value.is_null()) {
                validate_value(field, &value).await?;
                result.insert(translated, clean_value(field, value));
            }
        }
    }
    if !input.is_empty() {
        invalid!(metadata => "One or more custom fields are unknown.");
    }
    Ok(result)
}

fn clean_value(field: &Field, value: Value) -> Value {
    match (field.field_type.as_str(), value) {
        ("rich_text", Value::String(html)) => Value::String(ammonia::clean(&html)),
        (_, value) => value,
    }
}

async fn validate_value(field: &Field, value: &Value) -> laravel::Result<()> {
    let valid = match field.field_type.as_str() {
        "string" | "rich_text" => value.as_str().is_some_and(|text| {
            (!field.is_required || !text.trim().is_empty())
                && text.chars().count() <= field.validation_rules.max_length.unwrap_or(250_000)
        }),
        "date" => value
            .as_str()
            .is_some_and(|text| text.parse::<laravel::time::civil::Date>().is_ok()),
        "url" => value.as_str().is_some_and(|text| {
            text.len() <= 2048
                && !text.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\')
                && text.split_once("://").is_some_and(|(protocol, rest)| {
                    matches!(protocol, "http" | "https")
                        && rest
                            .split('/')
                            .next()
                            .is_some_and(|host| !host.is_empty() && !host.contains('@'))
                })
        }),
        "number" => value.as_f64().is_some_and(|number| {
            field.validation_rules.min.is_none_or(|min| number >= min)
                && field.validation_rules.max.is_none_or(|max| number <= max)
        }),
        "boolean" => value.is_boolean(),
        "array" => value.is_array(),
        "object" => value.is_object(),
        "media" => match value.as_i64() {
            Some(id) => Media::query()
                .filter(Media::id.eq(id))
                .shared_lock()
                .first()
                .await?
                .is_some(),
            None => false,
        },
        _ => false,
    };
    if !valid || (!field.options.is_empty() && !field.options.contains(value)) {
        invalid!(metadata => format!("Enter a valid value for {}.", field.label));
    }
    Ok(())
}

fn key_is_valid(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 80
        && key
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}
