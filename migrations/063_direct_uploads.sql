-- Files sent straight to object storage instead of through the app.
--
-- Cloudflare refuses a request body over its plan's limit (about 100 MB), so a
-- large listing never reached us however high our own limits were, and one that
-- did was held whole in the memory of a 2 GB server. The client now sends the
-- file to storage in signed parts, and publishes by naming the row here.
--
-- A row is one file on its way in. It is deleted when a listing or release
-- takes the file, or a day after it was last touched, along with the object.
CREATE TABLE IF NOT EXISTS direct_uploads (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- SET NULL, not CASCADE: the row is the only record of the stored object,
    -- so deleting an account must leave it for the sweep to clean up.
    user_id      UUID REFERENCES users(id) ON DELETE SET NULL,
    filename     TEXT NOT NULL,
    -- What the client said it would send. Checked against the stored object.
    byte_size    BIGINT NOT NULL,
    content_type VARCHAR(128) NOT NULL,
    storage_key  TEXT NOT NULL,
    multipart_id TEXT NOT NULL,
    -- uploading:  the client is sending parts
    -- processing: all parts are in; the server is hashing and reading the file
    -- ready:      can be published
    -- publishing: a publish request is using it right now
    -- failed:     `error` says why
    status       VARCHAR(16) NOT NULL DEFAULT 'uploading',
    error        TEXT,
    sha256       CHAR(64),
    -- What is inside a zip: its docs and file list, and a plugin's crate name.
    -- Read once while the file is on disk, so publishing never fetches it again.
    contents     JSONB,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_direct_uploads_user ON direct_uploads(user_id);
CREATE INDEX IF NOT EXISTS idx_direct_uploads_updated ON direct_uploads(updated_at);
