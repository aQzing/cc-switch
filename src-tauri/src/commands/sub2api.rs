//! Tauri commands for Sub2API integration.

use serde::{Deserialize, Serialize};

use crate::sub2api::{
    auth::{self, Sub2ApiAuth, Sub2ApiKey},
    client::Sub2ApiClient,
    sync::{self, SyncResult, SyncTarget},
};

/// Login result returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sub2ApiLoginResult {
    pub success: bool,
    pub email: Option<String>,
    pub base_url: Option<String>,
    pub message: Option<String>,
}

/// Status returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sub2ApiStatus {
    pub logged_in: bool,
    pub email: Option<String>,
    pub base_url: Option<String>,
    pub expired: bool,
}

/// API key list result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sub2ApiKeyListResult {
    pub success: bool,
    pub keys: Vec<Sub2ApiKey>,
    pub message: Option<String>,
}

/// Login to Sub2API service.
///
/// Stores credentials to ~/.cc-switch/sub2api_auth.json on success.
#[tauri::command]
pub async fn sub2api_login(
    email: String,
    password: String,
    base_url: String,
) -> Result<Sub2ApiLoginResult, String> {
    let client = Sub2ApiClient::new(&base_url);
    let auth_result = client.login(&email, &password).await?;

    let result = auth::save_auth(&auth_result)?;

    Ok(Sub2ApiLoginResult {
        success: true,
        email: Some(auth_result.email),
        base_url: Some(auth_result.base_url),
        message: Some("Login successful".into()),
    })
}

/// Logout from Sub2API (clear stored credentials).
#[tauri::command]
pub async fn sub2api_logout() -> Result<bool, String> {
    auth::clear_auth()?;
    Ok(true)
}

/// Get current Sub2API login status.
#[tauri::command]
pub async fn sub2api_get_status() -> Result<Sub2ApiStatus, String> {
    match auth::load_auth() {
        Some(auth) => Ok(Sub2ApiStatus {
            logged_in: true,
            expired: auth::is_token_expired(&auth),
            email: Some(auth.email),
            base_url: Some(auth.base_url),
        }),
        None => Ok(Sub2ApiStatus {
            logged_in: false,
            email: None,
            base_url: None,
            expired: false,
        }),
    }
}

/// List API keys from Sub2API.
///
/// If the stored token is expired, attempts a refresh first.
#[tauri::command]
pub async fn sub2api_list_keys() -> Result<Sub2ApiKeyListResult, String> {
    let mut auth = auth::load_auth()
        .ok_or_else(|| "Not logged in. Please login first.".to_string())?;

    // Refresh if expired
    if auth::is_token_expired(&auth) && !auth.refresh_token.is_empty() {
        let client = Sub2ApiClient::new(&auth.base_url);
        match client.refresh_token(&auth.refresh_token).await {
            Ok(new_auth) => {
                auth.access_token = new_auth.access_token;
                auth.refresh_token = new_auth.refresh_token;
                auth.expires_at = new_auth.expires_at;
                let _ = auth::save_auth(&auth);
            }
            Err(_) => {
                return Err("Token expired and refresh failed. Please login again.".into());
            }
        }
    }

    let client = Sub2ApiClient::new(&auth.base_url);
    let keys = client.list_api_keys(&auth.access_token).await?;

    let sub2api_keys: Vec<Sub2ApiKey> = keys
        .into_iter()
        .map(|k| Sub2ApiKey {
            id: k.id,
            name: k.name,
            key: k.key,
            status: k.status,
            group_id: k.group_id,
            quota: k.quota,
            used: k.used,
            created_at: k.created_at,
            expires_at: k.expires_at,
        })
        .collect();

    Ok(Sub2ApiKeyListResult {
        success: true,
        keys: sub2api_keys,
        message: None,
    })
}

/// Sync Sub2API credentials to configured agents.
///
/// `api_key` is the actual key string (e.g. sk-xxxxx).
/// `target` specifies which agents to sync to.
#[tauri::command]
pub async fn sub2api_sync_config(
    api_key: String,
    target: SyncTarget,
) -> Result<SyncResult, String> {
    let auth = auth::load_auth()
        .ok_or_else(|| "Not logged in. Please login first.".to_string())?;

    let result = sync::sync_all(&auth.base_url, &api_key, &target);
    Ok(result)
}
