//! Sending a large file straight to object storage.
//!
//! 1. `POST /marketplace/uploads` with a name and size returns signed URLs, one
//!    per part.
//! 2. The client `PUT`s each part to its URL and keeps the `ETag` it gets back.
//! 3. `POST /marketplace/uploads/:id/complete` with those tags. The server joins
//!    the parts, then reads the file in the background: its real size, its hash,
//!    and what is inside a zip.
//! 4. The client polls `GET /marketplace/uploads/:id` until it is `ready`, then
//!    publishes as usual, sending an `upload_id` field where `file` would go.
//!
//! The file never passes through this server's memory. It goes through its disk
//! once, in step 3, because the storage key is the hash of the contents and
//! only reading them gives that. That step is in the background, not in the
//! `complete` request, because Cloudflare gives up on a response after 100 s.
//!
//! Without object storage configured (local development) step 1 answers 404,
//! exactly like a server that predates this, and clients fall back to sending
//! the file in the publish request.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path as FsPath, PathBuf};

use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use renzora_models::direct_upload::DirectUpload;
use renzora_models::user::User;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::{error::ApiError, marketplace, middleware::AuthUser, AppState};

/// Bytes per part. Small enough that a dropped connection costs little to
/// resend, large enough that a 2 GB file is 64 requests. S3 needs at least 5 MB.
const PART_BYTES: i64 = 32 * 1024 * 1024;

/// How long the part URLs work. A 2 GB file on a 1 Mbit/s line takes 5 hours.
const URL_SECONDS: u32 = 12 * 60 * 60;

/// An upload untouched for this long is abandoned. Longer than [`URL_SECONDS`],
/// so nothing still able to send parts is swept away.
const STALE_HOURS: i32 = 24;

/// Uploads one account may have on the go. Each holds storage until it is
/// published or swept.
const MAX_OPEN_UPLOADS: i64 = 10;

/// Storage per creator unless `CREATOR_STORAGE_GB` says otherwise.
const DEFAULT_QUOTA_GB: i64 = 20;

/// Largest zip index read into memory. The index of a normal archive with
/// thousands of files is well under 1 MB; the zip reader allocates for whatever
/// the file claims, so a crafted one has to be refused before it is opened.
const MAX_ZIP_INDEX_BYTES: u32 = 32 * 1024 * 1024;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/uploads", post(start))
        .route("/uploads/:id", get(status).delete(cancel))
        .route("/uploads/:id/complete", post(complete))
}

// ── Requests ───────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct StartRequest {
    filename: String,
    size: i64,
}

#[derive(Serialize)]
struct StartResponse {
    id: Uuid,
    part_size: i64,
    parts: Vec<PartUrl>,
}

#[derive(Serialize)]
struct PartUrl {
    number: u32,
    url: String,
}

#[derive(Deserialize)]
struct CompleteRequest {
    parts: Vec<DonePart>,
}

#[derive(Deserialize)]
struct DonePart {
    number: u32,
    etag: String,
}

#[derive(Serialize)]
struct StatusResponse {
    id: Uuid,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl From<DirectUpload> for StatusResponse {
    fn from(u: DirectUpload) -> Self {
        Self { id: u.id, status: u.status, error: u.error }
    }
}

async fn start(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<StartRequest>,
) -> Result<Json<StartResponse>, ApiError> {
    let bucket = state.s3_bucket.as_ref().ok_or(ApiError::NotFound)?;

    // The name is shown and used as the download's name, never as a path.
    let filename = req.filename.replace('\\', "/");
    let filename = filename.rsplit('/').next().unwrap_or("").trim();
    if filename.is_empty() || filename.len() > 255 {
        return Err(ApiError::Validation("File name must be 1-255 characters".into()));
    }
    if req.size < 1 {
        return Err(ApiError::Validation("The file is empty".into()));
    }
    if req.size > marketplace::MAX_ASSET_FILE_BYTES as i64 {
        return Err(ApiError::Validation("File exceeds 2GB limit".into()));
    }
    if DirectUpload::count_for_user(&state.db, auth.user_id).await? >= MAX_OPEN_UPLOADS {
        return Err(ApiError::Validation(format!(
            "You already have {MAX_OPEN_UPLOADS} unfinished uploads. Unused ones are \
             removed after a day."
        )));
    }
    check_quota(&state, auth.user_id, req.size).await?;

    let content_type = marketplace::mime_from_extension(filename);
    let key = format!("private/incoming/{}", Uuid::new_v4());
    let multipart_id = bucket
        .initiate_multipart_upload(&key, &content_type)
        .await
        .map_err(|e| ApiError::Internal(format!("Could not start the upload: {e}")))?
        .upload_id;
    let upload = DirectUpload::create(
        &state.db,
        auth.user_id,
        filename,
        req.size,
        &content_type,
        &key,
        &multipart_id,
    )
    .await?;

    let mut parts = Vec::new();
    for number in 1..=part_count(req.size) {
        let query = [
            ("partNumber".to_string(), number.to_string()),
            ("uploadId".to_string(), multipart_id.clone()),
        ];
        let url = bucket
            .presign_put(&key, URL_SECONDS, None, Some(query.into_iter().collect()))
            .await
            .map_err(|e| ApiError::Internal(format!("Could not sign the upload: {e}")))?;
        parts.push(PartUrl { number, url });
    }

    Ok(Json(StartResponse { id: upload.id, part_size: PART_BYTES, parts }))
}

async fn status(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<StatusResponse>, ApiError> {
    let upload = DirectUpload::find_owned(&state.db, id, auth.user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(upload.into()))
}

async fn complete(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<CompleteRequest>,
) -> Result<(StatusCode, Json<StatusResponse>), ApiError> {
    let bucket = state.s3_bucket.as_ref().ok_or(ApiError::NotFound)?;
    let upload = DirectUpload::find_owned(&state.db, id, auth.user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    // A client that lost the answer to this request asks again.
    if matches!(upload.status.as_str(), "processing" | "ready") {
        return Ok((StatusCode::ACCEPTED, Json(upload.into())));
    }
    let parts = ordered_parts(req.parts, part_count(upload.byte_size))?;

    let Some(upload) =
        DirectUpload::transition(&state.db, id, auth.user_id, "uploading", "processing").await?
    else {
        return Err(ApiError::Conflict("This upload is already finished".into()));
    };

    let joined = bucket
        .complete_multipart_upload(&upload.storage_key, &upload.multipart_id, parts)
        .await;
    // S3 may answer 200 and put the failure in the body.
    let problem = match &joined {
        Ok(r) if r.status_code() == 200 && !String::from_utf8_lossy(r.as_slice()).contains("<Error>") => None,
        Ok(r) => Some(format!(
            "HTTP {}: {}",
            r.status_code(),
            String::from_utf8_lossy(r.as_slice())
        )),
        Err(e) => Some(e.to_string()),
    };
    if let Some(problem) = problem {
        tracing::warn!("direct upload {id}: could not join the parts: {problem}");
        // The parts are still there, so the client may complete again.
        DirectUpload::transition(&state.db, id, auth.user_id, "processing", "uploading").await?;
        return Err(ApiError::Validation(
            "Storage could not put the file together. Some parts may not have arrived; try again."
                .into(),
        ));
    }

    let response = StatusResponse::from(upload.clone());
    tokio::spawn(process(state.clone(), upload));
    Ok((StatusCode::ACCEPTED, Json(response)))
}

async fn cancel(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let upload = DirectUpload::find_owned(&state.db, id, auth.user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    // The server is using the object in these two; the sweep gets it later if
    // nothing comes of it.
    if matches!(upload.status.as_str(), "processing" | "publishing") {
        return Err(ApiError::Conflict("This upload is in use".into()));
    }
    discard(&state, &upload).await;
    Ok(StatusCode::NO_CONTENT)
}

fn part_count(size: i64) -> u32 {
    ((size + PART_BYTES - 1) / PART_BYTES) as u32
}

/// The parts in order, or why they cannot make up the file.
///
/// The tags are pasted into an XML request by the storage library without
/// escaping, so one with markup in it is refused. What a real tag looks like is
/// up to the storage provider: S3 uses hex, but does not promise to.
fn ordered_parts(
    mut parts: Vec<DonePart>,
    expected: u32,
) -> Result<Vec<s3::serde_types::Part>, ApiError> {
    parts.sort_by_key(|p| p.number);
    let complete = parts.len() == expected as usize
        && parts.iter().zip(1..).all(|(p, n)| p.number == n);
    if !complete {
        return Err(ApiError::Validation(format!("Expected parts 1 to {expected}")));
    }
    parts
        .into_iter()
        .map(|p| {
            let etag = p.etag.trim().trim_matches('"');
            if etag.is_empty()
                || etag.len() > 1024
                || !etag.chars().all(|c| c.is_ascii_graphic() && !"<>&\"'".contains(c))
            {
                return Err(ApiError::Validation(format!("Part {} has an invalid ETag", p.number)));
            }
            Ok(s3::serde_types::Part {
                part_number: p.number,
                etag: format!("\"{etag}\""),
            })
        })
        .collect()
}

/// Refuse an upload that would take a creator past their storage. Admins, who
/// publish the engine's own content, have no limit.
async fn check_quota(state: &AppState, user_id: Uuid, adding: i64) -> Result<(), ApiError> {
    let user = User::find_by_id(&state.db, user_id)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    if user.role == "admin" {
        return Ok(());
    }
    let quota_gb = std::env::var("CREATOR_STORAGE_GB")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(DEFAULT_QUOTA_GB);
    let used = DirectUpload::bytes_stored_by(&state.db, user_id).await?;
    if used + adding > quota_gb * 1024 * 1024 * 1024 {
        return Err(ApiError::Validation(format!(
            "This would go over your {quota_gb} GB of marketplace storage ({:.1} GB used). \
             Delete listings or old releases you no longer need, or ask us for more.",
            used as f64 / (1024.0 * 1024.0 * 1024.0)
        )));
    }
    Ok(())
}

// ── Reading a finished upload ──────────────────────────────────────────────

/// What publishing needs to know about a zip, read once.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ArchiveContents {
    pub entries: Vec<IndexedEntry>,
    /// A plugin's crate name, or why there is none. Only a plugin listing asks.
    pub crate_name: Result<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct IndexedEntry {
    pub path: String,
    pub size: i64,
    pub text: Option<String>,
}

/// Check, hash and index a joined upload, one at a time: each one takes up to
/// 2 GB of disk while it is read.
async fn process(state: AppState, upload: DirectUpload) {
    static ONE_AT_A_TIME: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
    let _turn = ONE_AT_A_TIME.acquire().await;

    let saved = match read_upload(&state, &upload).await {
        Ok((sha, contents)) => {
            DirectUpload::mark_ready(&state.db, upload.id, &sha, contents.as_ref()).await
        }
        Err(e) => {
            tracing::warn!("direct upload {}: {e}", upload.id);
            // The client gets a reason it can act on; storage internals stay
            // in the log.
            let reason = match &e {
                ApiError::Validation(m) => m.clone(),
                _ => "The server could not read the uploaded file. Try again.".into(),
            };
            DirectUpload::mark_failed(&state.db, upload.id, &reason).await
        }
    };
    if let Err(e) = saved {
        tracing::error!("direct upload {}: could not save its status: {e}", upload.id);
    }
}

async fn read_upload(
    state: &AppState,
    upload: &DirectUpload,
) -> Result<(String, Option<serde_json::Value>), ApiError> {
    let (file, sha) = TempFile::download(state, &upload.storage_key, upload.byte_size).await?;
    if !is_zip(&upload.filename) {
        return Ok((sha, None));
    }
    let contents = tokio::task::spawn_blocking(move || {
        let handle = file.open()?;
        let contents = read_contents(handle);
        drop(file);
        contents
    })
    .await
    .map_err(|e| ApiError::Internal(format!("Reading the archive failed: {e}")))??;
    let json = serde_json::to_value(&contents)
        .map_err(|e| ApiError::Internal(format!("Could not store the index: {e}")))?;
    Ok((sha, Some(json)))
}

pub(crate) fn is_zip(filename: &str) -> bool {
    filename.to_ascii_lowercase().ends_with(".zip")
}

/// Index a zip. A file that is not really one is refused here, where the person
/// is still waiting, rather than after the listing exists.
fn read_contents(mut file: std::fs::File) -> Result<ArchiveContents, ApiError> {
    let size = file.metadata().map(|m| m.len()).unwrap_or(0);
    check_zip_index(&mut file)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| ApiError::Validation(format!("Invalid zip file: {e}")))?;
    Ok(ArchiveContents {
        entries: marketplace::index_entries(&mut archive, size),
        crate_name: marketplace::crate_name_in(&mut archive).map_err(|e| e.to_string()),
    })
}

/// Refuse a zip whose index is absurdly large, before anything allocates for it.
pub(crate) fn check_zip_index(file: &mut (impl Read + Seek)) -> Result<(), ApiError> {
    let invalid = |_| ApiError::Validation("Invalid zip file".into());
    let len = file.seek(SeekFrom::End(0)).map_err(invalid)?;
    // The end record is 22 bytes plus a comment of at most 64 KB.
    let tail_len = len.min(22 + u16::MAX as u64);
    file.seek(SeekFrom::Start(len - tail_len)).map_err(invalid)?;
    let mut tail = Vec::with_capacity(tail_len as usize);
    file.take(tail_len).read_to_end(&mut tail).map_err(invalid)?;
    file.seek(SeekFrom::Start(0)).map_err(invalid)?;

    let end = tail
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .filter(|at| at + 22 <= tail.len())
        .ok_or_else(|| ApiError::Validation("Invalid zip file: it has no index".into()))?;
    let index_bytes = u32::from_le_bytes(tail[end + 12..end + 16].try_into().unwrap_or_default());
    if index_bytes > MAX_ZIP_INDEX_BYTES {
        return Err(ApiError::Validation("Zip contains too many entries".into()));
    }
    Ok(())
}

/// A file on local disk, removed when dropped.
pub(crate) struct TempFile(PathBuf);

impl TempFile {
    /// Copy a stored object to disk, returning it with its SHA-256. Fails if it
    /// is not exactly `expected` bytes.
    pub async fn download(
        state: &AppState,
        key: &str,
        expected: i64,
    ) -> Result<(Self, String), ApiError> {
        let failed = |e: &dyn std::fmt::Display| ApiError::Internal(format!("Reading {key} failed: {e}"));
        let url = marketplace::generate_presigned_url(state, key).await?;
        let mut response = reqwest::Client::new()
            .get(url)
            .send()
            .await
            .map_err(|e| failed(&e))?;
        if !response.status().is_success() {
            return Err(failed(&response.status()));
        }

        let temp = Self(std::env::temp_dir().join(format!("renzora-upload-{}", Uuid::new_v4())));
        let mut out = tokio::fs::File::create(&temp.0).await.map_err(|e| failed(&e))?;
        let mut hash = Sha256::new();
        let mut written = 0i64;
        while let Some(chunk) = response.chunk().await.map_err(|e| failed(&e))? {
            written += chunk.len() as i64;
            if written > expected {
                break;
            }
            hash.update(&chunk);
            out.write_all(&chunk).await.map_err(|e| failed(&e))?;
        }
        out.flush().await.map_err(|e| failed(&e))?;
        if written != expected {
            return Err(ApiError::Validation(
                "The uploaded file is not the size it was declared to be".into(),
            ));
        }
        Ok((temp, hex::encode(hash.finalize())))
    }

    pub fn path(&self) -> &FsPath {
        &self.0
    }

    pub fn open(&self) -> Result<std::fs::File, ApiError> {
        std::fs::File::open(self.path())
            .map_err(|e| ApiError::Internal(format!("Could not open the uploaded file: {e}")))
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

// ── Using an upload in a publish ───────────────────────────────────────────

/// The uploads one publish request is using.
///
/// Dropped without [`finish`](Self::finish), it hands them back as `ready`. A
/// publish has many ways to fail, most of them something the person can fix,
/// and none of them should cost a second multi-gigabyte upload.
pub(crate) struct Claims {
    state: AppState,
    user_id: Uuid,
    held: Vec<DirectUpload>,
}

impl Claims {
    pub fn new(state: &AppState, user_id: Uuid) -> Self {
        Self { state: state.clone(), user_id, held: Vec::new() }
    }

    pub async fn take(&mut self, id: &str) -> Result<DirectUpload, ApiError> {
        let id: Uuid = id
            .trim()
            .parse()
            .map_err(|_| ApiError::Validation("Invalid upload_id".into()))?;
        let claimed =
            DirectUpload::transition(&self.state.db, id, self.user_id, "ready", "publishing").await?;
        match claimed {
            Some(upload) => {
                self.held.push(upload.clone());
                Ok(upload)
            }
            None => Err(ApiError::Validation(
                "That upload is not ready, was already used, or has expired. Upload the file again."
                    .into(),
            )),
        }
    }

    /// The listing or release has the files: remove the incoming copies.
    pub async fn finish(mut self) {
        for upload in std::mem::take(&mut self.held) {
            discard(&self.state, &upload).await;
        }
    }
}

impl Drop for Claims {
    fn drop(&mut self) {
        if self.held.is_empty() {
            return;
        }
        let ids: Vec<Uuid> = self.held.iter().map(|u| u.id).collect();
        let db = self.state.db.clone();
        tokio::spawn(async move {
            if let Err(e) = DirectUpload::unclaim(&db, &ids).await {
                tracing::warn!("could not hand back direct uploads {ids:?}: {e}");
            }
        });
    }
}

// ── Cleaning up ────────────────────────────────────────────────────────────

/// Delete an upload and whatever it has in storage.
async fn discard(state: &AppState, upload: &DirectUpload) {
    if let Some(bucket) = &state.s3_bucket {
        if upload.status == "uploading" {
            if let Err(e) = bucket.abort_upload(&upload.storage_key, &upload.multipart_id).await {
                tracing::warn!("direct upload {}: could not abort: {e}", upload.id);
            }
        }
        // Deleting a missing object succeeds, so this is safe in every status.
        match bucket.delete_object(&upload.storage_key).await {
            Ok(r) if (200..300).contains(&r.status_code()) || r.status_code() == 404 => {}
            // Keep the row: it is the only record of the object, and the sweep
            // tries again.
            Ok(r) => {
                tracing::warn!("direct upload {}: delete returned {}", upload.id, r.status_code());
                return;
            }
            Err(e) => {
                tracing::warn!("direct upload {}: delete failed: {e}", upload.id);
                return;
            }
        }
    }
    if let Err(e) = DirectUpload::delete(&state.db, upload.id).await {
        tracing::warn!("direct upload {}: could not delete its row: {e}", upload.id);
    }
}

/// Finish what a restart interrupted, then clear abandoned uploads every hour.
pub async fn run_maintenance(state: AppState) {
    if state.s3_bucket.is_none() {
        return;
    }
    match DirectUpload::interrupted(&state.db).await {
        Ok(uploads) => {
            for upload in uploads {
                tokio::spawn(process(state.clone(), upload));
            }
        }
        Err(e) => tracing::warn!("could not resume direct uploads: {e}"),
    }
    loop {
        match DirectUpload::stale(&state.db, STALE_HOURS).await {
            Ok(uploads) => {
                for upload in &uploads {
                    discard(&state, upload).await;
                }
            }
            Err(e) => tracing::warn!("could not look for abandoned uploads: {e}"),
        }
        tokio::time::sleep(std::time::Duration::from_secs(60 * 60)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(number: u32, etag: &str) -> DonePart {
        DonePart { number, etag: etag.into() }
    }

    #[test]
    fn a_file_is_covered_by_its_parts() {
        assert_eq!(part_count(1), 1);
        assert_eq!(part_count(PART_BYTES), 1);
        assert_eq!(part_count(PART_BYTES + 1), 2);
        assert_eq!(part_count(marketplace::MAX_ASSET_FILE_BYTES as i64), 64);
    }

    #[test]
    fn parts_are_put_in_order_and_quoted() {
        let parts = ordered_parts(vec![part(2, "\"bb\""), part(1, "aa")], 2).unwrap();
        assert_eq!(parts[0].part_number, 1);
        assert_eq!(parts[0].etag, "\"aa\"");
        assert_eq!(parts[1].etag, "\"bb\"");
    }

    #[test]
    fn missing_repeated_and_malformed_parts_are_refused() {
        assert!(ordered_parts(vec![part(1, "aa")], 2).is_err());
        assert!(ordered_parts(vec![part(1, "aa"), part(1, "aa")], 2).is_err());
        assert!(ordered_parts(vec![part(1, "a</ETag><ETag>b")], 1).is_err());
    }

    #[test]
    fn a_zip_claiming_a_huge_index_is_refused() {
        let mut end = b"PK\x05\x06".to_vec();
        end.extend_from_slice(&[0; 8]);
        end.extend_from_slice(&u32::MAX.to_le_bytes());
        end.extend_from_slice(&[0; 6]);
        assert!(check_zip_index(&mut std::io::Cursor::new(end)).is_err());
        assert!(check_zip_index(&mut std::io::Cursor::new(b"not a zip".to_vec())).is_err());
    }
}
