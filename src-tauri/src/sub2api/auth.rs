//! Sub2API auth — persistent token storage for login sessions.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Persisted login session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sub2ApiAuth {
    pub base_url: String,
    pub access_token: String,
    pub refresh_token: String,
    /// Unix timestamp when the access token expires.
    pub expires_at: i64,
    pub email: String,
}

/// API key item returned by Sub2API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sub2ApiKey {
    pub id: i64,
    pub name: String,
    pub key: String,
    pub status: String,
    pub group_id: Option<i64>,
    pub quota: Option<f64>,
    pub used: Option<f64>,
    pub created_at: Option<String>,
    pub expires_at: Option<String>,
}

/// File path for persisted auth: ~/.cc-switch/sub2api_auth.json
fn auth_file_path() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    home.join(".cc-switch").join("sub2api_auth.json")
}

/// Save auth to disk.
pub fn save_auth(auth: &Sub2ApiAuth) -> Result<(), String> {
    let path = auth_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Create dir failed: {}", e))?;
    }
    let json = serde_json::to_string_pretty(auth)
        .map_err(|e| format!("Serialize error: {}", e))?;
    std::fs::write(&path, json)
        .map_err(|e| format!("Write file failed: {}", e))?;
    Ok(())
}

/// Load auth from disk (returns None if not found).
pub fn load_auth() -> Option<Sub2ApiAuth> {
    let path = auth_file_path();
    if !path.exists() {
        return None;
    }
    let content = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&content).ok()
}

/// Clear saved auth (logout).
pub fn clear_auth() -> Result<(), String> {
    let path = auth_file_path();
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|e| format!("Remove file failed: {}", e))?;
    }
    Ok(())
}

/// Check whether the token has expired (with 5-minute buffer).
pub fn is_token_expired(auth: &Sub2ApiAuth) -> bool {
    let now = chrono::Utc::now().timestamp();
    auth.expires_at - now < 300 // 5 minutes buffer
}
