//! A file on its way from a client straight into object storage.
//!
//! Every status change is one `UPDATE ... WHERE status = <expected>`, so two
//! requests racing on the same upload cannot both win: one gets the row back
//! and the other gets `None`. See migration 063 for what each status means.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DirectUpload {
    pub id: Uuid,
    /// `None` once the account is deleted; only the sweep still cares then.
    pub user_id: Option<Uuid>,
    pub filename: String,
    pub byte_size: i64,
    pub content_type: String,
    pub storage_key: String,
    pub multipart_id: String,
    pub status: String,
    pub error: Option<String>,
    pub sha256: Option<String>,
    pub contents: Option<serde_json::Value>,
}

const COLS: &str = "id, user_id, filename, byte_size, content_type, storage_key, multipart_id, status, error, sha256, contents";

impl DirectUpload {
    pub async fn create(
        pool: &PgPool,
        user_id: Uuid,
        filename: &str,
        byte_size: i64,
        content_type: &str,
        storage_key: &str,
        multipart_id: &str,
    ) -> Result<Self, sqlx::Error> {
        sqlx::query_as(&format!(
            "INSERT INTO direct_uploads (user_id, filename, byte_size, content_type, storage_key, multipart_id)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING {COLS}"
        ))
        .bind(user_id)
        .bind(filename)
        .bind(byte_size)
        .bind(content_type)
        .bind(storage_key)
        .bind(multipart_id)
        .fetch_one(pool)
        .await
    }

    /// An upload, only if it belongs to `user_id`.
    pub async fn find_owned(pool: &PgPool, id: Uuid, user_id: Uuid) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as(&format!(
            "SELECT {COLS} FROM direct_uploads WHERE id = $1 AND user_id = $2"
        ))
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn count_for_user(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar("SELECT COUNT(*) FROM direct_uploads WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(pool)
            .await
    }

    /// Move an owned upload from one status to another. `None` when it was not
    /// in `from`, which includes another request having just moved it.
    pub async fn transition(
        pool: &PgPool,
        id: Uuid,
        user_id: Uuid,
        from: &str,
        to: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as(&format!(
            "UPDATE direct_uploads SET status = $4, updated_at = NOW()
             WHERE id = $1 AND user_id = $2 AND status = $3 RETURNING {COLS}"
        ))
        .bind(id)
        .bind(user_id)
        .bind(from)
        .bind(to)
        .fetch_optional(pool)
        .await
    }

    /// Hand uploads back after a publish that did not happen, so the person can
    /// fix the listing and try again without sending the file a second time.
    pub async fn unclaim(pool: &PgPool, ids: &[Uuid]) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE direct_uploads SET status = 'ready', updated_at = NOW()
             WHERE id = ANY($1) AND status = 'publishing'",
        )
        .bind(ids)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn mark_ready(
        pool: &PgPool,
        id: Uuid,
        sha256: &str,
        contents: Option<&serde_json::Value>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE direct_uploads SET status = 'ready', sha256 = $2, contents = $3, updated_at = NOW()
             WHERE id = $1 AND status = 'processing'",
        )
        .bind(id)
        .bind(sha256)
        .bind(contents)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn mark_failed(pool: &PgPool, id: Uuid, error: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE direct_uploads SET status = 'failed', error = $2, updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(error)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM direct_uploads WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    /// Uploads nobody has touched for `hours`.
    pub async fn stale(pool: &PgPool, hours: i32) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as(&format!(
            "SELECT {COLS} FROM direct_uploads WHERE updated_at < NOW() - make_interval(hours => $1)"
        ))
        .bind(hours)
        .fetch_all(pool)
        .await
    }

    /// Uploads a restart interrupted while the server was reading them.
    pub async fn interrupted(pool: &PgPool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as(&format!(
            "SELECT {COLS} FROM direct_uploads WHERE status = 'processing'"
        ))
        .fetch_all(pool)
        .await
    }

    /// Bytes this creator is storing: every distinct file across all their
    /// releases, plus what they are uploading now.
    ///
    /// Distinct by content, because that is what is stored: publishing the same
    /// file in ten releases keeps one copy, so it counts once.
    pub async fn bytes_stored_by(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar(
            "SELECT (
                COALESCE((SELECT SUM(size) FROM (
                    SELECT DISTINCT ON (COALESCE(f.blob_sha::text, f.file_key)) f.file_size AS size
                    FROM asset_files f JOIN assets a ON a.id = f.asset_id
                    WHERE a.creator_id = $1 AND NOT f.archived
                ) files), 0)
              + COALESCE((SELECT SUM(byte_size) FROM direct_uploads WHERE user_id = $1), 0)
             )::bigint",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await
    }
}
