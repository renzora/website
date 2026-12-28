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
            dto.description = first_paragraph(&md, opts);
            dto.content_html = crate::docs_files::render_doc_html(&md, opts);
            // Archived versions repeat most of the current docs. Point search
            // engines at the current copy so the versions don't compete.
            let current = renzora_common::docs::default_version();
            let in_current = std::path::Path::new("docs").join(&current).join(format!("{slug}.md"));
            dto.canonical_version = if tokio::fs::try_exists(&in_current).await.unwrap_or(false) {
                current
            } else {
                version.clone()
            };
        }
    }
    // A missing page of a real version is a 404. An unknown version is a legacy
    // link the page's script redirects, so that one stays a 200.
    let missing = !slug.is_empty()
        && !dto.found
        && valid(&version)
        && std::path::Path::new("docs").join(&version).join("_sidebar.json").is_file();
    let mut response = render_with(dto, req).await;
    if missing {
        *response.status_mut() = axum::http::StatusCode::NOT_FOUND;
    }
    response
}

/// The first paragraph of a page as plain text, cut at a word near the length
/// search results show.
fn first_paragraph(md: &str, opts: pulldown_cmark::Options) -> String {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    const MAX: usize = 155;
    let mut text = String::new();
    let mut inside = false;
    let mut image = false;
    for event in Parser::new_ext(md, opts) {
        match event {
            Event::Start(Tag::Paragraph) => inside = true,
            Event::End(TagEnd::Paragraph) if !text.trim().is_empty() => break,
            Event::End(TagEnd::Paragraph) => inside = false,
            Event::Start(Tag::Image { .. }) => image = true,
            Event::End(TagEnd::Image) => image = false,
            Event::Text(t) | Event::Code(t) if inside && !image => text.push_str(&t),
            Event::SoftBreak | Event::HardBreak if inside => text.push(' '),
            _ => {}
        }
    }
    let text = text.trim();
    if text.chars().count() <= MAX {
        return text.to_string();
    }
    let cut: String = text.chars().take(MAX).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}\u{2026}", cut.trim_end_matches([',', ';', ':', '.']))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Render a page the way the server does and return its status and HTML.
    async fn get(path: &str) -> (u16, String) {
        // The docs and assets are read relative to the repository root.
        std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).unwrap();
        let _ = any_spawner::Executor::init_tokio();
        let req = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = match path.strip_prefix("/docs/") {
            Some(slug) => {
                let db = PgPool::connect_lazy("postgres://unused").unwrap();
                doc_article(db, slug.to_string(), req).await
            }
            None => leptos_axum::render_app_to_stream(Shell)(req).await,
        };
        let status = response.status().as_u16();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// The page's one canonical link tag.
    fn canonical(html: &str) -> &str {
        let tags: Vec<&str> = html
            .split('<')
            .filter(|t| t.starts_with("link") && t.contains(r#"rel="canonical""#))
            .collect();
        assert_eq!(tags.len(), 1, "{tags:?}");
        tags[0]
    }

    #[tokio::test]
    async fn home_targets_bevy_editor() {
        let (status, html) = get("/").await;
        assert_eq!(status, 200);
        assert!(html.contains("<title>Renzora: Free Open Source Bevy Editor"));
        assert!(canonical(&html).contains(r#"href="https://renzora.com/""#), "{}", canonical(&html));
        assert_eq!(html.matches("og:url").count(), 1);
        assert!(!html.contains("{VERSION}") && !html.contains("{SITE}"));
        let start = html.find("application/ld+json").unwrap();
        let json = &html[start..][html[start..].find('>').unwrap() + 1..];
        let json = &json[..json.find("</script>").unwrap()];
        serde_json::from_str::<serde_json::Value>(json).expect("valid JSON-LD");
    }

    #[tokio::test]
    async fn archived_docs_point_at_the_current_version() {
        let current = renzora_common::docs::default_version();
        let slug = "getting-started/welcome";
        for version in ["r1-alpha8", current.as_str()] {
            let (status, html) = get(&format!("/docs/{version}/{slug}")).await;
            assert_eq!(status, 200);
            assert!(canonical(&html).contains(&format!(
                r#"href="https://renzora.com/docs/{current}/{slug}""#
            )));
            assert!(html.contains(r#"content="Renzora is a game engine with its own editor"#));
        }
    }

    #[tokio::test]
    async fn only_missing_pages_of_real_versions_are_404() {
        let current = renzora_common::docs::default_version();
        assert_eq!(get(&format!("/docs/{current}/no-such-page")).await.0, 404);
        assert_eq!(get(&format!("/docs/{current}")).await.0, 200);
        // A legacy link without a version; the page's script redirects it.
        assert_eq!(get("/docs/getting-started/welcome").await.0, 200);
    }

    #[test]
    fn first_paragraph_is_plain_and_short() {
        let opts = pulldown_cmark::Options::empty();
        let md = "# Title\n\n![shot](a.png)\n\nUse **bold** and [links](b.md)\nhere.\n\nMore.";
        assert_eq!(first_paragraph(md, opts), "Use bold and links here.");
        let long = first_paragraph(&"word ".repeat(80), opts);
        assert!(long.chars().count() <= 156 && long.ends_with("word\u{2026}"));
    }
}
