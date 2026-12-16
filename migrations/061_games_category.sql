-- Games on the marketplace.
--
-- The standalone game store (017) was dropped in 050. Games now live in the
-- marketplace as one more category, so they get the marketplace's uploads,
-- releases, reviews, wallet purchases and library for free. `/games` is a
-- storefront over this category, not a separate catalogue.
--
-- A developer chooses how a game is offered with its price: free (0) puts it
-- on the site to play and download, priced sells it for wallet credits.
--
-- `featured` is curated by admins and lifts a listing into the hero and the
-- Featured shelf on `/games`. It is not game-specific: any listing can carry
-- it, and only the games page reads it today. `featured_at` orders the shelf,
-- newest pick first.
--
-- Icon is a `ph-*` token: the Docker build scans migrations when subsetting
-- the Phosphor font, so this is picked up automatically.

INSERT INTO categories (id, name, slug, description, icon, sort_order, max_file_size_mb, allowed_extensions) VALUES
    (gen_random_uuid(), 'Games', 'games',
     'Playable games built with Renzora: free to play or for sale',
     'ph-game-controller', 22, 2000, '{zip,rar,7z}')
ON CONFLICT DO NOTHING;

ALTER TABLE assets ADD COLUMN IF NOT EXISTS featured BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE assets ADD COLUMN IF NOT EXISTS featured_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_assets_featured ON assets (featured_at DESC) WHERE featured;
