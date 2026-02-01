use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// HTTPie configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Default options to prepend to command-line arguments
    #[serde(default)]
    pub default_options: Vec<String>,

    /// Default headers to include in all requests
    #[serde(default)]
    pub default_headers: Vec<String>,

    /// Additional configuration options (e.g., disable_update_warnings)
    #[serde(flatten)]
    pub options: HashMap<String, serde_json::Value>,

    /// Developer mode (show all errors, not serialized to config file)
    #[serde(skip)]
    pub developer_mode: bool,

    /// Version info file path (not serialized to config file)
    #[serde(skip)]
    pub version_info_file: PathBuf,
}

impl Config {
    /// Load configuration from the default location
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path();
        let mut config = Self::load_from(&config_path)?;

        // Initialize non-serialized fields
        config.version_info_file = Self::get_version_info_path();
        config.developer_mode = false;

        Ok(config)
    }

    /// Load configuration from a specific path
    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            let config = Config {
                version_info_file: Self::get_version_info_path(),
                ..Default::default()
            };
            return Ok(config);
        }

        let content = fs::read_to_string(path)
            .map_err(|e| Error::Config(format!("Failed to read config file: {}", e)))?;

        let mut config: Config = serde_json::from_str(&content)
            .map_err(|e| Error::Config(format!("Failed to parse config file: {}", e)))?;

        config.version_info_file = Self::get_version_info_path();

        Ok(config)
    }

    /// Get a configuration option by key
    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.options.get(key)
    }

    /// Get the default configuration file path
    ///
    /// This follows the same logic as Python HTTPie's config.py:
    /// 1. HTTPIE_CONFIG_DIR environment variable
    /// 2. Windows: %APPDATA%/httpie
    /// 3. Unix: Legacy ~/.httpie if it exists
    /// 4. Unix: XDG_CONFIG_HOME/httpie or ~/.config/httpie
    pub fn get_config_path() -> PathBuf {
        Self::get_default_config_dir().join("config.json")
    }

    /// Get the default configuration directory
    pub fn get_default_config_dir() -> PathBuf {
        // 1. Explicitly set through environment variable
        if let Ok(config_dir) = std::env::var("HTTPIE_CONFIG_DIR") {
            return PathBuf::from(config_dir);
        }

        // 2. Windows: use APPDATA
        #[cfg(target_os = "windows")]
        {
            if let Some(config_dir) = directories::BaseDirs::new() {
                // On Windows, use the roaming app data directory
                return config_dir.config_dir().join("httpie");
            }
        }

        // 3. Unix: Check for legacy ~/.httpie directory
        #[cfg(not(target_os = "windows"))]
        {
            if let Some(home_dir) = directories::BaseDirs::new() {
                let legacy_dir = home_dir.home_dir().join(".httpie");
                if legacy_dir.exists() {
                    return legacy_dir;
                }
            }
        }

        // 4. Unix: Use XDG_CONFIG_HOME or ~/.config
        #[cfg(not(target_os = "windows"))]
        {
            // Check XDG_CONFIG_HOME environment variable
            if let Ok(xdg_config_home) = std::env::var("XDG_CONFIG_HOME") {
                return PathBuf::from(xdg_config_home).join("httpie");
            }

            // Default to ~/.config/httpie
            if let Some(home_dir) = directories::BaseDirs::new() {
                return home_dir.home_dir().join(".config").join("httpie");
            }
        }

        // Last resort fallback
        PathBuf::from(".httpie")
    }

    /// Get the version info file path
    pub fn get_version_info_path() -> PathBuf {
        Self::get_default_config_dir().join("version_info.json")
    }

    /// Get the sessions directory path
    pub fn get_sessions_dir() -> PathBuf {
        Self::get_default_config_dir().join("sessions")
    }

    /// Save configuration to the default location
    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path();
        self.save_to(&config_path)
    }

    /// Save configuration to a specific path
    pub fn save_to(&self, path: &Path) -> Result<()> {
        // Ensure directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| Error::Config(format!("Failed to create config directory: {}", e)))?;
        }

        let content = serde_json::to_string_pretty(self)
            .map_err(|e| Error::Config(format!("Failed to serialize config: {}", e)))?;

        fs::write(path, content)
            .map_err(|e| Error::Config(format!("Failed to write config file: {}", e)))?;

        Ok(())
    }
}
