use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct Asset {
    pub id: Uuid,
    pub creator_id: Uuid,
    pub name: String,
    pub slug: String,
    /// The creator's claimed handle for this listing — unique across the whole
    /// marketplace, chosen on first publish and never changed. `slug` is
    /// generated and `name` is free text; this is the one identifier a tool can
    /// be told in advance and match on later.
    pub marketplace_id: String,
    pub description: String,
    pub category: String,
    pub price_credits: i64,
    pub file_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub version: String,
    pub downloads: i64,
    pub views: i64,
    pub published: bool,
    pub rating_sum: i64,
    pub rating_count: i32,
    pub tags: Vec<String>,
    pub licence: String,
    pub ai_generated: bool,
    pub metadata: serde_json::Value,
    pub download_filename: String,
    pub subcategory: String,
    pub credit_name: String,
    pub credit_url: String,
    pub multi_file: bool,
    pub legacy_file_url: Option<String>,
    /// Picked by an admin for the `/games` hero and Featured shelf.
    #[sqlx(default)]
    pub featured: bool,
    /// Whether the files can be browsed on the marketplace (migration 062).
    pub show_source: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Asset joined with creator username for listing.
#[derive(Debug, sqlx::FromRow)]
pub struct AssetWithCreator {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub category: String,
    pub price_credits: i64,
    pub thumbnail_url: Option<String>,
    pub version: String,
    pub downloads: i64,
    pub views: i64,
    pub creator_name: String,
    pub creator_avatar_url: Option<String>,
    pub rating_sum: i64,
    pub rating_count: i32,
    pub tags: Vec<String>,
    /// Curated by an admin for the `/games` hero and Featured shelf. Defaulted
    /// so the queries that do not select it still map.
    #[sqlx(default)]
    pub featured: bool,
}

impl Asset {
    pub async fn create(
        pool: &PgPool,
        creator_id: Uuid,
        name: &str,
        description: &str,
        category: &str,
        price_credits: i64,
        version: &str,
    ) -> Result<Self, sqlx::Error> {
        Self::create_full(pool, creator_id, name, description, category, price_credits, version, &[], "standard", false, serde_json::Value::Object(Default::default()), "", "", "", "", None).await
    }

    pub async fn create_full(
        pool: &PgPool,
        creator_id: Uuid,
        name: &str,
        description: &str,
        category: &str,
        price_credits: i64,
        version: &str,
        tags: &[String],
        licence: &str,
        ai_generated: bool,
        metadata: serde_json::Value,
        download_filename: &str,
        subcategory: &str,
        credit_name: &str,
        credit_url: &str,
        marketplace_id: Option<&str>,
    ) -> Result<Self, sqlx::Error> {
        let id = Uuid::new_v4();
        let slug = slugify(name, id);
        // An uploader that claims nothing gets its slug, which is unique by
        // construction. That keeps the website and editor forms working
        // unchanged — neither has a field for this — while a CLI publish can
        // claim a real handle.
        let marketplace_id = marketplace_id.unwrap_or(&slug).to_string();
        let now = OffsetDateTime::now_utc();

        // Force free if credited from another creator
        let effective_price = if !credit_name.is_empty() { 0 } else { price_credits };

        sqlx::query_as::<_, Asset>(
            r#"
            INSERT INTO assets (id, creator_id, name, slug, marketplace_id, description, category, price_credits, version, tags, licence, ai_generated, metadata, download_filename, subcategory, credit_name, credit_url, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $18, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $17)
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(creator_id)
        .bind(name)
        .bind(&slug)
        .bind(description)
        .bind(category)
        .bind(effective_price)
        .bind(version)
        .bind(tags)
        .bind(licence)
        .bind(ai_generated)
        .bind(metadata)
        .bind(download_filename)
        .bind(subcategory)
        .bind(credit_name)
        .bind(credit_url)
        .bind(now)
        .bind(&marketplace_id)
        .fetch_one(pool)
        .await
    }

    /// Look a listing up by its claimed handle, case-insensitively — `Clouds`
    /// and `clouds` are the same claim, which is what the unique index says too.
    pub async fn find_by_marketplace_id(
        pool: &PgPool,
        marketplace_id: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Asset>("SELECT * FROM assets WHERE lower(marketplace_id) = lower($1)")
            .bind(marketplace_id)
            .fetch_optional(pool)
            .await
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Asset>("SELECT * FROM assets WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    pub async fn find_by_slug(pool: &PgPool, slug: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Asset>("SELECT * FROM assets WHERE slug = $1")
            .bind(slug)
            .fetch_optional(pool)
            .await
    }

    pub async fn list_published(
        pool: &PgPool,
        query: Option<&str>,
        category: Option<&str>,
        sort: &str,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<AssetWithCreator>, i64), sqlx::Error> {
        Self::list_published_filtered(
            pool, query, category, None, None, sort, page, per_page, None, None, None, None,
        )
        .await
    }

    pub async fn list_published_filtered(
        pool: &PgPool,
        query: Option<&str>,
        category: Option<&str>,
        subcategory: Option<&str>,
        tag: Option<&str>,
        sort: &str,
        page: i64,
        per_page: i64,
        free_only: Option<bool>,
        min_rating: Option<i32>,
        max_price: Option<i64>,
        engine_ordinal: Option<i32>,
    ) -> Result<(Vec<AssetWithCreator>, i64), sqlx::Error> {
        let offset = (page - 1) * per_page;

        let order_clause = match sort {
            "newest" => "a.created_at DESC",
            "popular" => "a.downloads DESC",
            "most_viewed" => "a.views DESC",
            "price_asc" => "a.price_credits ASC",
            "price_desc" => "a.price_credits DESC",
            "top_rated" => "CASE WHEN a.rating_count > 0 THEN a.rating_sum::float / a.rating_count ELSE 0 END DESC",
            // For a shelf that shows a handful of a category rather than its
            // ranking — the editor's home page. Sorting the whole filtered set
            // means the sample is drawn from EVERY asset in the category, which
            // is the point: taking the first ten of `popular` showed the same
            // ten forever, and shuffling those ten client-side only reordered
            // the same top slice.
            //
            // Deliberately not offered as a browse sort. The ordering is chosen
            // per request, so `LIMIT/OFFSET` paging over it can repeat or skip
            // rows — invisible for a shelf that never pages, and broken for a
            // grid that does. A seeded variant (`setseed`) would page coherently
            // if that is ever wanted.
            //
            // `RANDOM()` sorts the whole result set, which is fine at this
            // catalogue's size and is already narrowed by the category filter.
            // If a single category ever reaches tens of thousands of rows this
            // wants `TABLESAMPLE` or a `random() < k` prefilter instead.
            "random" => "RANDOM()",
            // Admin picks first, newest pick leading, then the rest by
            // downloads. What the `/games` storefront asks for, so one request
            // fills both its hero and its shelves.
            "featured" => "a.featured DESC, a.featured_at DESC NULLS LAST, a.downloads DESC",
            _ => "a.created_at DESC",
        };

        let free_filter = free_only.unwrap_or(false);
        let min_r = min_rating.unwrap_or(0);
        let max_p = max_price.unwrap_or(-1);

        let assets = sqlx::query_as::<_, AssetWithCreator>(&format!(
            r#"
            SELECT a.id, a.name, a.slug, a.description, a.category, a.price_credits,
                   a.thumbnail_url,
                   -- The version THIS engine would get, not the listing's own.
                   -- A card saying 2.0.0 that installs 1.0.11 is worse than no
                   -- filter at all. With no engine asking, the listing's column
                   -- is left exactly as it was rather than quietly replaced.
                   CASE WHEN $10::int IS NULL THEN a.version
                        ELSE COALESCE(rel.version, a.version) END AS version,
                   a.downloads, a.views, u.username AS creator_name,
                   u.avatar_url AS creator_avatar_url, a.rating_sum, a.rating_count, a.tags,
                   a.featured
            FROM assets a
            JOIN users u ON u.id = a.creator_id
            -- The one release this engine resolves, if any. A lateral rather
            -- than a second query because it has to do double duty: it supplies
            -- the version shown AND, by coming back empty, says the listing has
            -- nothing this engine can run.
            LEFT JOIN LATERAL (
                SELECT r.version
                FROM asset_releases r
                LEFT JOIN engine_versions ev ON ev.version = r.min_engine_version
                WHERE r.asset_id = a.id
                  AND (r.min_engine_version IS NULL OR ev.ordinal <= $10::int)
                ORDER BY semver_key(r.version) DESC
                LIMIT 1
            ) rel ON $10::int IS NOT NULL
            WHERE a.published = true
              AND ($1::text IS NULL OR a.name ILIKE '%' || $1 || '%' OR a.description ILIKE '%' || $1 || '%' OR $1 = ANY(a.tags))
              AND ($2::text IS NULL OR $2 = 'all' OR a.category = $2)
              AND ($5::bool = false OR a.price_credits = 0)
              AND ($6::int = 0 OR (a.rating_count > 0 AND a.rating_sum::float / a.rating_count >= $6::float))
              AND ($7::bigint = -1 OR a.price_credits <= $7)
              AND ($8::text IS NULL OR a.subcategory = $8)
              AND ($9::text IS NULL OR $9 = ANY(a.tags))
              -- Hide a listing only when we positively know it has nothing for
              -- this engine. An asset with no releases at all is not evidence of
              -- incompatibility, it is an asset that predates releases, and
              -- whole categories of them (materials, themes) are in that state.
              AND ($10::int IS NULL
                   OR rel.version IS NOT NULL
                   OR NOT EXISTS (SELECT 1 FROM asset_releases r2 WHERE r2.asset_id = a.id))
            ORDER BY {order_clause}
            LIMIT $3 OFFSET $4
            "#,
        ))
        .bind(query)
        .bind(category)
        .bind(per_page)
        .bind(offset)
        .bind(free_filter)
        .bind(min_r)
        .bind(max_p)
        .bind(subcategory)
        .bind(tag)
        .bind(engine_ordinal)
        .fetch_all(pool)
        .await?;

        let total: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)::bigint
            FROM assets a
            WHERE a.published = true
              AND ($1::text IS NULL OR a.name ILIKE '%' || $1 || '%' OR a.description ILIKE '%' || $1 || '%' OR $1 = ANY(a.tags))
              AND ($2::text IS NULL OR $2 = 'all' OR a.category = $2)
              AND ($3::bool = false OR a.price_credits = 0)
              AND ($4::int = 0 OR (a.rating_count > 0 AND a.rating_sum::float / a.rating_count >= $4::float))
              AND ($5::bigint = -1 OR a.price_credits <= $5)
              AND ($6::text IS NULL OR a.subcategory = $6)
              AND ($7::text IS NULL OR $7 = ANY(a.tags))
              -- Must match the page query's filter exactly, or the pager counts
              -- rows the grid never shows and offers a last page that is empty.
              AND ($8::int IS NULL
                   OR EXISTS (
                       SELECT 1 FROM asset_releases r
                       LEFT JOIN engine_versions ev ON ev.version = r.min_engine_version
                       WHERE r.asset_id = a.id
                         AND (r.min_engine_version IS NULL OR ev.ordinal <= $8::int))
                   OR NOT EXISTS (SELECT 1 FROM asset_releases r2 WHERE r2.asset_id = a.id))
            "#,
        )
        .bind(query)
        .bind(category)
        .bind(free_filter)
        .bind(min_r)
        .bind(max_p)
        .bind(subcategory)
        .bind(tag)
        .bind(engine_ordinal)
        .fetch_one(pool)
        .await?;

        Ok((assets, total.0))
    }

    pub async fn list_by_creator(
        pool: &PgPool,
        creator_id: Uuid,
    ) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Asset>(
            "SELECT * FROM assets WHERE creator_id = $1 ORDER BY created_at DESC",
        )
        .bind(creator_id)
        .fetch_all(pool)
        .await
    }

    pub async fn update_file_url(
        pool: &PgPool,
        id: Uuid,
        file_url: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE assets SET file_url = $1, updated_at = NOW() WHERE id = $2")
            .bind(file_url)
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn update_thumbnail_url(
        pool: &PgPool,
        id: Uuid,
        thumbnail_url: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE assets SET thumbnail_url = $1, updated_at = NOW() WHERE id = $2")
            .bind(thumbnail_url)
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn update_metadata(
        pool: &PgPool,
        id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
        price_credits: Option<i64>,
        version: Option<&str>,
        published: Option<bool>,
    ) -> Result<Self, sqlx::Error> {
        sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets SET
                name = COALESCE($2, name),
                description = COALESCE($3, description),
                price_credits = COALESCE($4, price_credits),
                version = COALESCE($5, version),
                published = COALESCE($6, published),
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(description)
        .bind(price_credits)
        .bind(version)
        .bind(published)
        .fetch_one(pool)
        .await
    }

    pub async fn update_extended(
        pool: &PgPool,
        id: Uuid,
        tags: Option<&[String]>,
        licence: Option<&str>,
        ai_generated: Option<bool>,
        metadata: Option<serde_json::Value>,
        download_filename: Option<&str>,
        subcategory: Option<&str>,
        credit_name: Option<&str>,
        credit_url: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        if let Some(tags) = tags {
            sqlx::query("UPDATE assets SET tags = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(tags).execute(pool).await?;
        }
        if let Some(licence) = licence {
            sqlx::query("UPDATE assets SET licence = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(licence).execute(pool).await?;
        }
        if let Some(ai) = ai_generated {
            sqlx::query("UPDATE assets SET ai_generated = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(ai).execute(pool).await?;
        }
        if let Some(meta) = metadata {
            sqlx::query("UPDATE assets SET metadata = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(meta).execute(pool).await?;
        }
        if let Some(filename) = download_filename {
            sqlx::query("UPDATE assets SET download_filename = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(filename).execute(pool).await?;
        }
        if let Some(sub) = subcategory {
            sqlx::query("UPDATE assets SET subcategory = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(sub).execute(pool).await?;
        }
        if let Some(cn) = credit_name {
            sqlx::query("UPDATE assets SET credit_name = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(cn).execute(pool).await?;
            // Force price to 0 if credited
            if !cn.is_empty() {
                sqlx::query("UPDATE assets SET price_credits = 0, updated_at = NOW() WHERE id = $1")
                    .bind(id).execute(pool).await?;
            }
        }
        if let Some(cu) = credit_url {
            sqlx::query("UPDATE assets SET credit_url = $2, updated_at = NOW() WHERE id = $1")
                .bind(id).bind(cu).execute(pool).await?;
        }
        Ok(())
    }

    /// List all assets owned/purchased by a user (via user_assets table).
    pub async fn list_purchased_by_user(
        pool: &PgPool,
        user_id: Uuid,
    ) -> Result<(Vec<AssetWithCreator>, i64), sqlx::Error> {
        let assets = sqlx::query_as::<_, AssetWithCreator>(
            r#"
            SELECT a.id, a.name, a.slug, a.description, a.category, a.price_credits,
                   a.thumbnail_url, a.version, a.downloads, a.views, u.username AS creator_name,
                   u.avatar_url AS creator_avatar_url, a.rating_sum, a.rating_count, a.tags
            FROM assets a
            JOIN users u ON u.id = a.creator_id
            WHERE a.id IN (
                SELECT asset_id FROM user_assets WHERE user_id = $1
                UNION
                SELECT id FROM assets WHERE creator_id = $1
            )
            ORDER BY a.created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

        let total = assets.len() as i64;
        Ok((assets, total))
    }

    /// Count one download: the running total on the asset, and today's bucket in
    /// the daily rollup the marketplace graphs read.
    ///
    /// The two are written together here rather than at the call sites, because
    /// a handler that remembered one and forgot the other would leave a graph
    /// that quietly disagrees with the number printed above it.
    pub async fn increment_downloads(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE assets SET downloads = downloads + 1 WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;
        crate::asset_stats::bump_download(pool, id).await?;
        Ok(())
    }

    /// Record a view. Returns true if this was a new unique view (incremented the counter).
    pub async fn record_view(pool: &PgPool, id: Uuid, ip_hash: &str, user_id: Option<Uuid>) -> Result<bool, sqlx::Error> {
        // Insert a view record; if the IP already viewed this entity, update the timestamp
        // only if enough time has passed (24h cooldown).
        let result = sqlx::query(
            r#"
            INSERT INTO page_views (entity_type, entity_id, ip_hash, user_id)
            VALUES ('asset', $1, $2, $3)
            ON CONFLICT (entity_type, entity_id, ip_hash)
            DO UPDATE SET viewed_at = NOW(), user_id = COALESCE(EXCLUDED.user_id, page_views.user_id)
            WHERE page_views.viewed_at < NOW() - INTERVAL '24 hours'
            "#,
        )
        .bind(id)
        .bind(ip_hash)
        .bind(user_id)
        .execute(pool)
        .await?;

        if result.rows_affected() > 0 {
            sqlx::query("UPDATE assets SET views = views + 1 WHERE id = $1")
                .bind(id)
                .execute(pool)
                .await?;
            // Only on the counted view, never on one the cooldown swallowed, so
            // the series sums to the total beside it.
            crate::asset_stats::bump_view(pool, id).await?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

/// Check if a user owns a specific asset.
pub async fn user_owns_asset(
    pool: &PgPool,
    user_id: Uuid,
    asset_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result: Option<(Uuid,)> = sqlx::query_as(
        "SELECT user_id FROM user_assets WHERE user_id = $1 AND asset_id = $2",
    )
    .bind(user_id)
    .bind(asset_id)
    .fetch_optional(pool)
    .await?;
    Ok(result.is_some())
}

/// Grant ownership of an asset to a user.
pub async fn grant_asset_ownership(
    pool: &PgPool,
    user_id: Uuid,
    asset_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO user_assets (user_id, asset_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(asset_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub fn slugify_text(name: &str, id: Uuid) -> String {
    slugify(name, id)
}

fn slugify(name: &str, id: Uuid) -> String {
    let base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    // Trim leading/trailing dashes and collapse multiple dashes
    let trimmed: String = base
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    // Append short UUID suffix for uniqueness
    let short_id = &id.to_string()[..8];
    format!("{trimmed}-{short_id}")
}
