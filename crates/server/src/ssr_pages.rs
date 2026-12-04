//! Server-rendered content pages (SEO). Each handler fetches its data from the
//! DB, injects it into Leptos context, and renders the app so the page
//! component can emit crawlable HTML + per-page meta. Only content pages that
//! benefit from SEO are wired here; app/auth pages keep the generic SSR handler.

use axum::{body::Body, http::Request, response::Response};
use leptos::prelude::provide_context;
use sqlx::PgPool;

use renzora_common::ssr::{AssetSsr, DocSsr};
use renzora_models::asset::Asset;
use renzora_models::user::User;
use renzora_web::shell::Shell;

/// Render the Leptos app with `ctx` available via `use_context` in components.
async fn render_with<T>(ctx: T, req: Request<Body>) -> Response
where
    T: Clone + Send + Sync + 'static,
{
    let render = leptos_axum::render_app_to_stream_with_context(
        move || provide_context(ctx.clone()),
        Shell,
    );
    render(req).await
}

/// `GET /docs/:version/*slug` — read the markdown file, render it, and SSR it.
pub async fn doc_article(db_unused: PgPool, full_slug: String, req: Request<Body>) -> Response {
    let _ = db_unused; // docs are file-based; keep the uniform handler shape
    let full = full_slug.trim_matches('/');
    let (version, slug) = match full.split_once('/') {
        Some((v, s)) => (v.to_string(), crate::docs_files::page_slug(s).to_string()),
        None => (full.to_string(), String::new()),
    };
    let valid = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/' | '.')) && !s.contains("..");
    // Screenshots live beside the pages (`docs/<version>/images/foo.png`), so
    // they version with the text and sync from the engine repo with it. A
    // page links them relatively, which resolves to this same route.
    if let Some(response) = doc_image(full, valid).await {
        return response;
    }
    let mut dto = DocSsr { version: version.clone(), slug: slug.clone(), ..Default::default() };
    if valid(&version) && !slug.is_empty() && valid(&slug) {
        let path = std::path::Path::new("docs").join(&version).join(format!("{slug}.md"));
        if let Ok(md) = tokio::fs::read_to_string(&path).await {
            let title = md
                .lines()
                .find(|l| l.starts_with("# "))
                .map(|l| l.trim_start_matches("# ").trim().to_string())
                .unwrap_or_else(|| slug.replace(['-', '/'], " "));
            let mut opts = pulldown_cmark::Options::empty();
            opts.insert(pulldown_cmark::Options::ENABLE_TABLES);
            opts.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
            dto.found = true;
            dto.is_page = true;
            dto.title = title;
            dto.content_html = crate::docs_files::render_doc_html(&md, opts);
        }
    }
    render_with(dto, req).await
}

/// Serve an image file from a docs version folder, or `None` when the path is
/// not an image (so it renders as a page). Only whitelisted image extensions
/// are served, never the markdown or `_sidebar.json`.
async fn doc_image(full: &str, valid: fn(&str) -> bool) -> Option<Response> {
    let ext = full.rsplit_once('.')?.1.to_ascii_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        _ => return None,
    };
    let not_found = || {
        Response::builder()
            .status(axum::http::StatusCode::NOT_FOUND)
            .body(Body::empty())
            .unwrap_or_default()
    };
    if !valid(full) {
        return Some(not_found());
    }
    let bytes = match tokio::fs::read(std::path::Path::new("docs").join(full)).await {
        Ok(bytes) => bytes,
        Err(_) => return Some(not_found()),
    };
    Some(
        Response::builder()
            .header(axum::http::header::CONTENT_TYPE, mime)
            .header(axum::http::header::CACHE_CONTROL, "public, max-age=3600")
            .body(Body::from(bytes))
            .unwrap_or_default(),
    )
}

/// `GET /marketplace/asset/:slug` — SEO landing for a marketplace asset.
pub async fn asset_detail(db: PgPool, slug: String, req: Request<Body>) -> Response {
    let dto = match Asset::find_by_slug(&db, &slug).await {
        Ok(Some(a)) => {
            let seller = User::find_by_id(&db, a.creator_id)
                .await
                .ok()
                .flatten()
                .map(|u| u.username)
                .unwrap_or_default();
            AssetSsr {
                found: true,
                name: a.name,
                slug: a.slug,
                description: a.description,
                category: a.category,
                price_credits: a.price_credits,
                thumbnail_url: a.thumbnail_url,
                downloads: a.downloads,
                rating_count: a.rating_count,
                seller,
            }
        }
        _ => AssetSsr::default(),
    };
    render_with(dto, req).await
}
