//! Sub2API config sync — write base_url + API key to each agent's config files.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Which agents to sync to.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncTarget {
    pub codex: bool,
    pub opencode: bool,
    pub hermes: bool,
}

/// Result of a sync operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub codex: Option<String>,
    pub opencode: Option<String>,
    pub hermes: Option<String>,
    pub success: bool,
}

fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// Sync to Codex: write ~/.codex/auth.json + config.toml
pub fn sync_to_codex(base_url: &str, api_key: &str) -> Result<(), String> {
    let codex_dir = home_dir().join(".codex");
    std::fs::create_dir_all(&codex_dir)
        .map_err(|e| format!("Create codex dir failed: {}", e))?;

    // Write auth.json — just the API key
    let auth_path = codex_dir.join("auth.json");
    let auth_json = serde_json::json!({
        "OPENAI_API_KEY": api_key,
    });
    let auth_str = serde_json::to_string_pretty(&auth_json)
        .map_err(|e| format!("Serialize auth error: {}", e))?;
    std::fs::write(&auth_path, auth_str)
        .map_err(|e| format!("Write auth.json failed: {}", e))?;

    // Write config.toml — set base_url and model
    let config_path = codex_dir.join("config.toml");
    let clean_url = base_url.trim_end_matches('/');
    let config_toml = format!(
        r#"model_provider = "ccswitch"
model = "gpt-5.4-mini"
model_reasoning_effort = "high"
disable_response_storage = true

[model_providers.ccswitch]
name = "ccswitch"
base_url = "{}/v1"
wire_api = "responses"
requires_openai_auth = true
"#,
        clean_url
    );
    std::fs::write(&config_path, config_toml)
        .map_err(|e| format!("Write config.toml failed: {}", e))?;

    Ok(())
}

/// Sync to OpenCode: write ~/.config/opencode/opencode.json
pub fn sync_to_opencode(base_url: &str, api_key: &str) -> Result<(), String> {
    let opencode_dir = home_dir().join(".config").join("opencode");
    std::fs::create_dir_all(&opencode_dir)
        .map_err(|e| format!("Create opencode dir failed: {}", e))?;

    let config_path = opencode_dir.join("opencode.json");

    // Read existing config or create new
    let mut config: serde_json::Value = if config_path.exists() {
        let content = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Read config failed: {}", e))?;
        serde_json::from_str(&content)
            .unwrap_or_else(|_| serde_json::json!({}))
    } else {
        serde_json::json!({
            "$schema": "https://opencode.ai/config.json"
        })
    };

    let clean_url = base_url.trim_end_matches('/');

    // Ensure providers object exists
    if config.get("providers").is_none() {
        config["providers"] = serde_json::json!({});
    }

    // Add/update ccswitch provider
    let provider_config = serde_json::json!({
        "@ai-sdk/openai-compatible",
        {
            "name": "Sub2API",
            "npm": "@ai-sdk/openai-compatible",
            "apiKey": api_key,
            "baseURL": format!("{}/v1", clean_url),
        }
    });

    // Set as default model provider if no default exists
    if config.get("model").is_none() {
        config["model"] = serde_json::json!({
            "default": "ccswitch",
        });
    }

    let config_str = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Serialize config error: {}", e))?;
    std::fs::write(&config_path, config_str)
        .map_err(|e| format!("Write opencode.json failed: {}", e))?;

    Ok(())
}

/// Sync to Hermes: write ~/.hermes/config.yaml base_url + api_key
pub fn sync_to_hermes(base_url: &str, api_key: &str) -> Result<(), String> {
    let hermes_dir = home_dir().join(".hermes");
    std::fs::create_dir_all(&hermes_dir)
        .map_err(|e| format!("Create hermes dir failed: {}", e))?;

    let config_path = hermes_dir.join("config.yaml");

    // Read existing config or create minimal
    let mut config_str = if config_path.exists() {
        std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Read config failed: {}", e))?
    } else {
        String::from("model:\n  default: custom/sub2api\n")
    };

    let clean_url = base_url.trim_end_matches('/');

    // Simple text-based update: set or replace model.base_url and model.api_key
    if config_str.contains("base_url:") {
        // Replace existing base_url line
        let lines: Vec<&str> = config_str.lines().collect();
        let mut new_lines = Vec::new();
        let mut found_base_url = false;
        for line in &lines {
            if line.trim_start().starts_with("base_url:") && !found_base_url {
                let indent = line.len() - line.trim_start().len();
                new_lines.push(format!("{}base_url: "{}/v1"", " ".repeat(indent), clean_url));
                found_base_url = true;
            } else {
                new_lines.push(line.to_string());
            }
        }
        config_str = new_lines.join("\n");
    } else {
        // Append base_url under model section
        config_str.push_str(&format!("  base_url: "{}/v1"\n", clean_url));
    }

    if config_str.contains("api_key:") {
        let lines: Vec<&str> = config_str.lines().collect();
        let mut new_lines = Vec::new();
        let mut found = false;
        for line in &lines {
            if line.trim_start().starts_with("api_key:") && !found {
                let indent = line.len() - line.trim_start().len();
                new_lines.push(format!("{}api_key: "{}"", " ".repeat(indent), api_key));
                found = true;
            } else {
                new_lines.push(line.to_string());
            }
        }
        config_str = new_lines.join("\n");
    } else {
        config_str.push_str(&format!("  api_key: "{}"\n", api_key));
    }

    // Also update .env file
    let env_path = hermes_dir.join(".env");
    let env_content = if env_path.exists() {
        std::fs::read_to_string(&env_path)
            .map_err(|e| format!("Read .env failed: {}", e))?
    } else {
        String::new()
    };

    let mut env_lines: Vec<String> = env_content
        .lines()
        .filter(|l| !l.starts_with("LARK_API_KEY=") && !l.starts_with("FEISHU_APP_ID="))
        .map(|l| l.to_string())
        .collect();

    env_lines.push(format!("LARK_API_KEY={}", api_key));

    let env_str = env_lines.join("\n");
    std::fs::write(&env_path, env_str)
        .map_err(|e| format!("Write .env failed: {}", e))?;

    Ok(())
}

/// Sync to all enabled targets.
pub fn sync_all(
    base_url: &str,
    api_key: &str,
    target: &SyncTarget,
) -> SyncResult {
    let mut result = SyncResult {
        codex: None,
        opencode: None,
        hermes: None,
        success: true,
    };

    if target.codex {
        match sync_to_codex(base_url, api_key) {
            Ok(()) => result.codex = Some("Synced".into()),
            Err(e) => {
                result.codex = Some(format!("Error: {}", e));
                result.success = false;
            }
        }
    }

    if target.opencode {
        match sync_to_opencode(base_url, api_key) {
            Ok(()) => result.opencode = Some("Synced".into()),
            Err(e) => {
                result.opencode = Some(format!("Error: {}", e));
                result.success = false;
            }
        }
    }

    if target.hermes {
        match sync_to_hermes(base_url, api_key) {
            Ok(()) => result.hermes = Some("Synced".into()),
            Err(e) => {
                result.hermes = Some(format!("Error: {}", e));
                result.success = false;
            }
        }
    }

    result
}
