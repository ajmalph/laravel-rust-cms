use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;
use std::io::Cursor;

use crate::{
    actions::access,
    models::{Media, Post, PostMediaReference, PostTypeField, RevisionMediaReference, Setting, User},
};

const DISK: &str = "local";

#[laravel::query]
pub struct Filters {
    search: Option<String>,
    category: Option<String>,
    #[default = 1]
    page: u32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Upload {
    #[validate(
        required,
        mimes("jpg", "png", "webp", "gif", "pdf", "docx", "xlsx", "pptx", "mp4", "webm"),
        max_kilobytes(20480)
    )]
    file: UploadedFile,
    #[validate(max_length(250))]
    alt_text: Option<String>,
    #[validate(max_length(250))]
    alt_text_ar: Option<String>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    access::require(actor.id, "media.manage").await?;
    let permissions = access::permissions(actor.id).await?;
    let search = filters.search.as_deref().unwrap_or("");
    let category = filters.category.as_deref().unwrap_or("");
    let page = filters.page.clamp(1, 100_000);
    let mut query = Media::query();
    if !search.is_empty() {
        query = query.filter(Media::original_name.contains(search));
    }
    if !category.is_empty() {
        let prefix = format!("{category}/");
        query = query.filter(Media::mime_type.starts_with(prefix));
    }
    let rows = query
        .order_by(Media::id.desc())
        .offset(u64::from(page - 1) * 24)
        .limit(25)
        .get()
        .await?;
    let media: Vec<_> = rows
        .iter()
        .take(24)
        .map(|file| {
            json!({
                "id": file.id, "original_name": file.original_name, "mime_type": file.mime_type,
                "file_size": file.file_size, "alt_text": file.alt_text, "alt_text_ar": file.alt_text_ar,
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Media",
        props! { media, permissions, search, category, page, next => rows.len() > 24 },
    )
    .encrypt_history(true))
}

pub async fn store(Authenticated(actor): Authenticated<User>, form: ValidRequest<Upload>) -> laravel::Result<Response> {
    access::require(actor.id, "media.manage").await?;
    let client_name: String = form
        .file
        .client_name()
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\'))
        .take(255)
        .collect();
    let mime = form
        .file
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_owned();
    let size = form.file.size() as i64;
    let variant = if mime.starts_with("image/") {
        let upload = form.file.clone();
        let result = laravel::task::spawn_blocking(move || make_thumbnail(upload.path())).await?;
        let Ok(variant) = result else {
            invalid!(file => "Use a valid image up to 4096 pixels wide and high.");
        };
        Some(variant)
    } else {
        None
    };
    let path = form.file.store("cms-media").disk(DISK).await?;
    let thumbnail = thumbnail_path(&path);
    let disk = storage::disk(DISK)?;
    if let Some((_, _, bytes)) = &variant
        && let Err(error) = disk.put(&thumbnail, bytes.as_slice()).await
    {
        let _ = disk.delete(&path).await;
        return Err(error);
    }
    let width = variant.as_ref().map(|(width, _, _)| *width);
    let height = variant.as_ref().map(|(_, height, _)| *height);
    let name = path.rsplit('/').next().unwrap_or(&path);
    let uploader = actor.id as i64;
    let result = db::transaction(async |_| {
        let media = create!(Media {
            original_name: &client_name,
            file_name: name,
            file_path: &path,
            disk: DISK,
            mime_type: &mime,
            file_size: size,
            alt_text: &form.alt_text,
            alt_text_ar: &form.alt_text_ar,
            uploaded_by: uploader,
            width: width,
            height: height,
        })
        .await?;
        access::audit(actor.id, "uploaded", "media", media.id).await?;
        Ok(media.id)
    })
    .await;
    let id = match result {
        Ok(id) => id,
        Err(error) => {
            for key in [&path, &thumbnail] {
                if let Err(cleanup_error) = disk.delete(key).await {
                    tracing::warn!(%cleanup_error, "CMS upload cleanup failed");
                }
            }
            return Err(error);
        }
    };
    if form.request().wants_json() {
        return Ok((
            StatusCode::CREATED,
            Json(json!({ "id": id, "original_name": client_name })),
        )
            .into_response());
    }
    Ok(Redirect::back().with("status", "File uploaded.").into_response())
}

pub async fn show(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<FileResponse> {
    access::require(actor.id, "media.manage").await?;
    let media = Media::find_or_fail(id).await?;
    file_response(&media.disk, &media.file_path, &media.mime_type, &media.original_name)
}

pub fn file_response(disk: &str, path: &str, mime: &str, name: &str) -> laravel::Result<FileResponse> {
    if Media::IMAGE_TYPES.contains(&mime) || matches!(mime, "video/mp4" | "video/webm") {
        storage::disk(disk)?.response(path)
    } else {
        Ok(storage::disk(disk)?.download(path)?.name(name))
    }
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    access::require(actor.id, "media.manage").await?;
    let (disk, path) = db::transaction(async |_| {
        let media = Media::query()
            .filter(Media::id.eq(id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let value = json!(id);
        let referenced = Post::query().filter(Post::featured_image_id.eq(id)).exists().await?
            || PostMediaReference::query()
                .filter(PostMediaReference::media_value.eq(&value))
                .exists()
                .await?
            || Setting::query()
                .filter(Setting::kind.eq("media") & Setting::value.eq(&value))
                .exists()
                .await?
            || PostTypeField::query()
                .filter(PostTypeField::field_type.eq("media") & PostTypeField::default_value.eq(&value))
                .exists()
                .await?
            || RevisionMediaReference::query()
                .filter(RevisionMediaReference::media_value.eq(&value))
                .exists()
                .await?;
        if referenced {
            invalid!(file => "This file is referenced by content, settings, or a revision.");
        }
        Media::query().filter(Media::id.eq(id)).delete().await?;
        access::audit(actor.id, "deleted", "media", id).await?;
        Ok((media.disk, media.file_path))
    })
    .await?;
    let disk = storage::disk(&disk)?;
    for key in [&path, &thumbnail_path(&path)] {
        if let Err(error) = disk.delete(key).await {
            tracing::warn!(%error, media_id = id, "CMS file cleanup failed");
        }
    }
    Ok(Redirect::back().with("status", "File removed."))
}

pub async fn thumbnail(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<FileResponse> {
    access::require(actor.id, "media.manage").await?;
    let media = Media::query()
        .filter(Media::id.eq(id) & Media::mime_type.is_in(Media::IMAGE_TYPES))
        .first()
        .await?
        .or_abort(404)?;
    let path = media.file_path;
    let disk = storage::disk(&media.disk)?;
    let thumbnail = thumbnail_path(&path);
    if disk.exists(&thumbnail).await? {
        disk.response(&thumbnail)
    } else {
        disk.response(&path)
    }
}

fn thumbnail_path(path: &str) -> String {
    format!("{path}.thumb.webp")
}

fn make_thumbnail(path: &std::path::Path) -> image::ImageResult<(i32, i32, Vec<u8>)> {
    let mut reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(80 * 1024 * 1024);
    reader.limits(limits);
    let original = reader.decode()?;
    let mut bytes = Cursor::new(Vec::new());
    original
        .thumbnail(480, 360)
        .write_to(&mut bytes, image::ImageFormat::WebP)?;
    Ok((original.width() as i32, original.height() as i32, bytes.into_inner()))
}
