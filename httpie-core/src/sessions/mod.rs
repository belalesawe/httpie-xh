//! Session management module
//!
//! This module provides functionality for managing HTTPie sessions including:
//! - Session file loading and saving
//! - Version tracking and upgrading
//! - Legacy format migration

pub mod legacy;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::Config;

pub const SESSIONS_DIR_NAME: &str = "sessions";

/// Session data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// HTTPie version that last modified this session
    #[serde(rename = "__meta__")]
    pub meta: SessionMeta,

    /// Authentication credentials
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<SessionAuth>,

    /// Cookies stored in the session
    #[serde(default)]
    pub cookies: Value,

    /// Headers stored in the session
    #[serde(default)]
    pub headers: Value,

    /// Additional session data
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMeta {
    pub about: String,
    pub help: String,
    pub httpie: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionAuth {
    #[serde(rename = "type")]
    pub auth_type: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Session {
    /// Load a session from a file
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read session file: {}", path.display()))?;

        let session: Session = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse session file: {}", path.display()))?;

        Ok(session)
    }

    /// Save the session to a file
    pub fn save(&self, path: &Path, bump_version: bool) -> Result<()> {
        let mut session = self.clone();

        if bump_version {
            session.meta.httpie = env!("CARGO_PKG_VERSION").to_string();
        }

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(&session)?;
        fs::write(path, content)?;

        Ok(())
    }

    /// Check if this is a new (non-existent) session
    pub fn is_new(&self) -> bool {
        // A session is considered new if it has default/empty values
        self.meta.httpie.is_empty()
    }

    /// Get the version of this session
    pub fn version(&self) -> &str {
        &self.meta.httpie
    }
}

impl Default for Session {
    fn default() -> Self {
        Session {
            meta: SessionMeta {
                about: "HTTPie session file".to_string(),
                help: "https://httpie.io/docs/cli/sessions".to_string(),
                httpie: String::new(),
            },
            auth: None,
            cookies: Value::Object(serde_json::Map::new()),
            headers: Value::Object(serde_json::Map::new()),
            extra: HashMap::new(),
        }
    }
}

/// Get the sessions directory path
pub fn get_sessions_dir() -> Result<PathBuf> {
    let config_path = Config::get_config_path();
    let config_dir = config_path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Invalid config path"))?;
    Ok(config_dir.join(SESSIONS_DIR_NAME))
}

/// Get a specific session file path
pub fn get_session_path(hostname: &str, session_name: &str) -> Result<PathBuf> {
    let sessions_dir = get_sessions_dir()?;
    Ok(sessions_dir
        .join(hostname)
        .join(format!("{}.json", session_name)))
}

/// Load a session by hostname and name
pub fn load_session(hostname: &str, session_name: &str) -> Result<Session> {
    let path = get_session_path(hostname, session_name)?;

    if !path.exists() {
        // Return a default session marked as new
        return Ok(Session::default());
    }

    Session::load(&path)
}

/// Convert headers from dict format to list format
pub fn materialize_headers(headers: &Value) -> Value {
    match headers {
        Value::Object(map) => {
            let list: Vec<Value> = map
                .iter()
                .map(|(name, value)| {
                    serde_json::json!({
                        "name": name,
                        "value": value
                    })
                })
                .collect();
            Value::Array(list)
        }
        _ => headers.clone(),
    }
}
