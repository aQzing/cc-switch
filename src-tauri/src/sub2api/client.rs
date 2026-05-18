//! Sub2API HTTP client — login, token refresh, API key management.

use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::auth::Sub2ApiAuth;

/// Sub2API login response (from POST /api/v1/auth/login).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub code: Option<i64>,
    pub message: Option<String>,
    pub data: Option<LoginData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginData {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<i64>,
    pub token_type: Option<String>,
    pub user: Option<serde_json::Value>,
}

/// Sub2API API key item (from GET /api/v1/keys).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyItem {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub group_id: Option<i64>,
    #[serde(default)]
    pub quota: Option<f64>,
    #[serde(default)]
    pub used: Option<f64>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

/// API key list response wrapper.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyListResponse {
    pub code: Option<i64>,
    pub message: Option<String>,
    pub data: Option<serde_json::Value>,
}

/// Sub2API HTTP client.
pub struct Sub2ApiClient {
    base_url: String,
    http: Client,
}

impl Sub2ApiClient {
    pub fn new(base_url: &str) -> Self {
        let base = base_url.trim_end_matches('/').to_string();
        Self {
            base_url: base,
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap_or_default(),
        }
    }

    /// Normalize base URL — accept both bare domain and /api/v1 suffixed forms.
    fn api_base(&self) -> String {
        let base = self.base_url.trim_end_matches('/');
        if base.ends_with("/api/v1") {
            base.to_string()
        } else {
            format!("{}/api/v1", base)
        }
    }

    /// POST /api/v1/auth/login — authenticate with email + password.
    pub async fn login(
        &self,
        email: &str,
        password: &str,
    ) -> Result<Sub2ApiAuth, String> {
        let url = format!("{}/auth/login", self.api_base());
        let body = serde_json::json!({
            "email": email,
            "password": password,
        });

        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| format!("Read body failed: {}", e))?;

        if !status.is_success() {
            return Err(format!("HTTP {}: {}", status, text));
        }

        let parsed: LoginResponse =
            serde_json::from_str(&text).map_err(|e| format!("Parse error: {}", e))?;

        let data = parsed.data.ok_or_else(|| {
            let msg = parsed.message.unwrap_or_else(|| "Login failed".into());
            format!("Login error: {}", msg)
        })?;

        let expires_in = data.expires_in.unwrap_or(86400);
        let expires_at = chrono::Utc::now().timestamp() + expires_in;

        Ok(Sub2ApiAuth {
            base_url: self.base_url.clone(),
            access_token: data.access_token,
            refresh_token: data.refresh_token.unwrap_or_default(),
            expires_at,
            email: email.to_string(),
        })
    }

    /// POST /api/v1/auth/refresh — refresh an expired access token.
    pub async fn refresh_token(
        &self,
        refresh_token: &str,
    ) -> Result<Sub2ApiAuth, String> {
        let url = format!("{}/auth/refresh", self.api_base());
        let body = serde_json::json!({
            "refresh_token": refresh_token,
        });

        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| format!("Read body failed: {}", e))?;

        if !status.is_success() {
            return Err(format!("HTTP {}: {}", status, text));
        }

        let parsed: LoginResponse =
            serde_json::from_str(&text).map_err(|e| format!("Parse error: {}", e))?;

        let data = parsed.data.ok_or_else(|| {
            let msg = parsed.message.unwrap_or_else(|| "Refresh failed".into());
            format!("Refresh error: {}", msg)
        })?;

        let expires_in = data.expires_in.unwrap_or(86400);
        let expires_at = chrono::Utc::now().timestamp() + expires_in;

        Ok(Sub2ApiAuth {
            base_url: self.base_url.clone(),
            access_token: data.access_token,
            refresh_token: data.refresh_token.unwrap_or_default(),
            expires_at,
            email: String::new(), // will be filled by caller
        })
    }

    /// GET /api/v1/keys — list user API keys.
    pub async fn list_api_keys(
        &self,
        token: &str,
    ) -> Result<Vec<ApiKeyItem>, String> {
        let url = format!("{}/keys", self.api_base());
        let resp = self
            .http
            .get(&url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| format!("Read body failed: {}", e))?;

        if !status.is_success() {
            return Err(format!("HTTP {}: {}", status, text));
        }

        let parsed: ApiKeyListResponse =
            serde_json::from_str(&text).map_err(|e| format!("Parse error: {}", e))?;

        // data is a paginated object with a "data" array inside
        let data_value = parsed.data.ok_or_else(|| {
            let msg = parsed.message.unwrap_or_else(|| "No data".into());
            format!("Error: {}", msg)
        })?;

        // Try to extract the items array — could be { "data": [...] } or just [...]
        let items: Vec<ApiKeyItem> = if let Some(arr) = data_value.as_array() {
            serde_json::from_value(serde_json::Value::Array(arr.clone()))
                .map_err(|e| format!("Parse items error: {}", e))?
        } else if let Some(data_obj) = data_value.get("data") {
            if let Some(arr) = data_obj.as_array() {
                serde_json::from_value(serde_json::Value::Array(arr.clone()))
                    .map_err(|e| format!("Parse items error: {}", e))?
            } else {
                return Err("Unexpected data format".into());
            }
        } else {
            return Err("Unexpected data format".into());
        };

        Ok(items)
    }

    /// GET /api/v1/user/profile — get user profile info.
    pub async fn get_profile(
        &self,
        token: &str,
    ) -> Result<serde_json::Value, String> {
        let url = format!("{}/user/profile", self.api_base());
        let resp = self
            .http
            .get(&url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| format!("Read body failed: {}", e))?;

        if !status.is_success() {
            return Err(format!("HTTP {}: {}", status, text));
        }

        let parsed: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("Parse error: {}", e))?;

        Ok(parsed)
    }
}
