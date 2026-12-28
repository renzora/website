//! The docs version config (`docs/_versions.json`), shared by the server and
//! the server-rendered pages.

/// The current docs version, which is also the current engine release.
pub fn default_version() -> String {
    std::fs::read_to_string("docs/_versions.json")
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.get("default")?.as_str().map(str::to_string))
        .unwrap_or_else(|| "r1-alpha9".to_string())
}
