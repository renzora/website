//! Browser play for games: the web export inside a `games` listing, served so
//! it can run in an iframe on renzora.com or on anyone else's site.
//!
//! A listing is playable when its current release holds an `index.html`. The
//! shallowest one is the build's root, so an archive can carry a web export
//! beside desktop builds (`web/index.html`) or be nothing but one.
//!
//! ## Why the files are sandboxed
//!
//! The build is code a stranger uploaded, served from our origin. Every
//! response carries `Content-Security-Policy: sandbox` without
//! `allow-same-origin`, so the browser gives the game an opaque origin: it
//! cannot read renzora.com's storage (where the session token lives), and its
//! requests to our API carry no credentials. That makes its own `fetch` of
//! the `.wasm` and assets cross-origin, hence `Access-Control-Allow-Origin: *`.
//! The cost is that the game cannot use `localStorage` either, so web saves do
//! not persist. A separate user-content domain would lift that; this keeps it
//! safe without one.
//!
//! ## Access
//!
//! Files live under `/api/play/:id/:key/…`. Relative URLs inside the build
//! resolve under the same prefix, so the key rides along on every request
//! without cookies or headers, which an iframe on a third-party page could not
//! send anyway. The key is `free` for a free game and a short-lived signed
//! token for a paid one, handed out by `/session` only to its buyers and its
//! creator.

use axum::{
    extract::{Extension, Path, State},
    http::HeaderMap,
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Json, Router,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use renzora_models::asset::{self, Asset};
use renzora_models::asset_file::AssetFile;
use renzora_models::asset_release::AssetRelease;

use crate::error::ApiError;
use crate::AppState;

/// The key a free game's files are served under.
const FREE_KEY: &str = "free";

/// How long a paid game's play link works. Long enough for a session, short
/// enough that a shared link stops working.
const PLAY_TOKEN_HOURS: i64 = 6;

/// What a game's iframe may do. No `allow-same-origin`: that one flag is what
/// keeps the build out of renzora.com's storage (see the module docs).
const SANDBOX: &str = "sandbox allow-scripts allow-pointer-lock allow-popups allow-forms allow-modals allow-downloads";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/:slug/session", get(session))
        .route("/:id/:key", get(add_slash))
        .route("/:id/:key/", get(serve_index))
        .route("/:id/:key/*path", get(serve_path))
}

#[derive(Serialize, Deserialize)]
struct PlayClaims {
    sub: Uuid,
    /// The listing this token plays, so one game's link cannot open another.
    aid: Uuid,
    exp: i64,
    token_type: String,
}

fn sign_play_token(user_id: Uuid, asset_id: Uuid, secret: &str) -> Result<String, ApiError> {
    let claims = PlayClaims {
        sub: user_id,
        aid: asset_id,
        exp: (OffsetDateTime::now_utc() + Duration::hours(PLAY_TOKEN_HOURS)).unix_timestamp(),
        token_type: "play".into(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|e| ApiError::Internal(format!("Could not sign play token: {e}")))
}

/// The directory a release's web build lives in (`""` or `"web/"`), or `None`
/// when the release has no `index.html` and so nothing to play.
pub(crate) async fn web_root(state: &AppState, release_id: Uuid) -> Result<Option<String>, ApiError> {
    let path: Option<String> = sqlx::query_scalar(
        "SELECT path FROM asset_files
          WHERE release_id = $1 AND (path = 'index.html' OR path LIKE '%/index.html')
          ORDER BY length(path) - length(replace(path, '/', '')), length(path)
          LIMIT 1",
    )
    .bind(release_id)
    .fetch_optional(&state.db)
    .await?;
    Ok(path.map(|p| p.trim_end_matches("index.html").to_string()))
}

/// Whether a listing has a build that runs in the browser.
pub(crate) async fn is_playable(state: &AppState, asset: &Asset) -> Result<bool, ApiError> {
    if asset.category != "games" {
        return Ok(false);
    }
    let Some(release) = AssetRelease::resolve(&state.db, asset.id, None).await? else {
        return Ok(false);
    };
    Ok(web_root(state, release.id).await?.is_some())
}

#[derive(Serialize)]
struct PlaySession {
    id: Uuid,
    name: String,
    slug: String,
    thumbnail_url: Option<String>,
    price_credits: i64,
    creator_name: String,
    playable: bool,
    /// The build's entry point, present when the caller may play it now.
    url: Option<String>,
    /// A paid game the caller has not bought (or is not signed in for).
    needs_purchase: bool,
}

/// `GET /api/play/:slug/session` — can the caller play this, and where.
async fn session(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Extension(jwt_secret): Extension<crate::middleware::JwtSecret>,
) -> Result<Json<PlaySession>, ApiError> {
    let asset = Asset::find_by_slug(&state.db, &slug)
        .await?
        .ok_or(ApiError::NotFound)?;
    let user_id = crate::marketplace::optional_user(&headers, &jwt_secret);
    let is_creator = user_id == Some(asset.creator_id);
    if !asset.published && !is_creator {
        return Err(ApiError::NotFound);
    }
    let creator_name: String = sqlx::query_scalar("SELECT username FROM users WHERE id = $1")
        .bind(asset.creator_id)
        .fetch_optional(&state.db)
        .await?
        .unwrap_or_default();

    let playable = is_playable(&state, &asset).await?;
    let (url, needs_purchase) = if !playable {
        (None, false)
    } else if asset.price_credits == 0 {
        (Some(format!("/api/play/{}/{FREE_KEY}/", asset.id)), false)
    } else {
        let owns = match user_id {
            Some(uid) if is_creator => Some(uid),
            Some(uid) if asset::user_owns_asset(&state.db, uid, asset.id).await? => Some(uid),
            _ => None,
        };
        match owns {
            Some(uid) => {
                let token = sign_play_token(uid, asset.id, &jwt_secret.0)?;
                (Some(format!("/api/play/{}/{token}/", asset.id)), false)
            }
            None => (None, true),
        }
    };

    Ok(Json(PlaySession {
        id: asset.id,
        name: asset.name,
        slug: asset.slug,
        thumbnail_url: asset.thumbnail_url,
        price_credits: asset.price_credits,
        creator_name,
        playable,
        url,
        needs_purchase,
    }))
}

/// The build's relative URLs only resolve under a trailing slash.
async fn add_slash(Path((id, key)): Path<(Uuid, String)>) -> Redirect {
    Redirect::permanent(&format!("/api/play/{id}/{key}/"))
}

async fn serve_index(
    State(state): State<AppState>,
    Path((id, key)): Path<(Uuid, String)>,
) -> Result<Response, ApiError> {
    serve(state, id, key, String::new()).await
}

async fn serve_path(
    State(state): State<AppState>,
    Path((id, key, path)): Path<(Uuid, String, String)>,
) -> Result<Response, ApiError> {
    serve(state, id, key, path).await
}

async fn serve(state: AppState, id: Uuid, key: String, path: String) -> Result<Response, ApiError> {
    let asset = Asset::find_by_id(&state.db, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if asset.category != "games" {
        return Err(ApiError::NotFound);
    }

    // Who is asking decides only whether they may; the bytes are the same.
    let paid = asset.price_credits > 0;
    if key == FREE_KEY {
        if paid || !asset.published {
            return Err(ApiError::Unauthorized);
        }
    } else {
        let mut validation = Validation::default();
        validation.validate_exp = true;
        let claims = decode::<PlayClaims>(
            &key,
            &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
            &validation,
        )
        .map_err(|_| ApiError::Unauthorized)?
        .claims;
        if claims.token_type != "play" || claims.aid != asset.id {
            return Err(ApiError::Unauthorized);
        }
    }

    let release = AssetRelease::resolve(&state.db, id, None)
        .await?
        .ok_or(ApiError::NotFound)?;
    let root = web_root(&state, release.id).await?.ok_or(ApiError::NotFound)?;

    let rel = match path.trim_start_matches('/') {
        "" => "index.html".to_string(),
        p if p.ends_with('/') => format!("{p}index.html"),
        p => p.to_string(),
    };
    let clean = crate::marketplace::sanitize_archive_path(&rel).ok_or(ApiError::NotFound)?;
    let file = AssetFile::find_by_path(&state.db, release.id, &format!("{root}{clean}"))
        .await?
        .ok_or(ApiError::NotFound)?;
    let bytes = crate::marketplace::file_bytes(&state, &file).await?;

    Ok((
        [
            ("content-type", content_type(&clean)),
            ("content-security-policy", SANDBOX),
            ("access-control-allow-origin", "*"),
            ("cross-origin-resource-policy", "cross-origin"),
            ("x-content-type-options", "nosniff"),
            (
                "cache-control",
                // A paid game's bytes sit behind its key; nothing shared may keep them.
                if paid { "private, max-age=3600" } else { "public, max-age=300" },
            ),
        ],
        bytes,
    )
        .into_response())
}

fn content_type(path: &str) -> &'static str {
    let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "txt" | "ron" | "toml" | "rhai" | "lua" | "wgsl" => "text/plain; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "ktx2" => "image/ktx2",
        "glb" => "model/gltf-binary",
        "gltf" => "model/gltf+json",
        "ogg" => "audio/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Route conflicts panic when the router is built, i.e. at server start,
    /// which `cargo check` cannot see.
    #[test]
    fn router_builds() {
        let _ = router();
    }

    #[test]
    fn wasm_and_html_types() {
        assert_eq!(content_type("pkg/game_bg.wasm"), "application/wasm");
        assert!(content_type("index.html").starts_with("text/html"));
        assert!(content_type("game.js").starts_with("text/javascript"));
        assert_eq!(content_type("assets/blob"), "application/octet-stream");
    }
}
