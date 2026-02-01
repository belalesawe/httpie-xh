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
            let mut config = Config::default();
            config.version_info_file = Self::get_version_info_path();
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
    pub fn get_config_path() -> PathBuf {
        // Check environment variable first
        if let Ok(config_dir) = std::env::var("HTTPIE_CONFIG_DIR") {
            return PathBuf::from(config_dir).join("config.json");
        }

        // Use platform-specific config directory
        if let Some(config_dir) = directories::ProjectDirs::from("", "", "httpie") {
            return config_dir.config_dir().join("config.json");
        }

        // Fallback to home directory
        if let Some(home_dir) = directories::BaseDirs::new() {
            return home_dir.home_dir().join(".httpie").join("config.json");
        }

        // Last resort fallback
        PathBuf::from(".httpie/config.json")
    }

    /// Get the version info file path
    pub fn get_version_info_path() -> PathBuf {
        // Check environment variable first
        if let Ok(config_dir) = std::env::var("HTTPIE_CONFIG_DIR") {
            return PathBuf::from(config_dir).join("version_info.json");
        }

        // Use platform-specific config directory
        if let Some(config_dir) = directories::ProjectDirs::from("", "", "httpie") {
            return config_dir.config_dir().join("version_info.json");
        }

        // Fallback to home directory
        if let Some(home_dir) = directories::BaseDirs::new() {
            return home_dir.home_dir().join(".httpie").join("version_info.json");
        }

        // Last resort fallback
        PathBuf::from(".httpie/version_info.json")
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
