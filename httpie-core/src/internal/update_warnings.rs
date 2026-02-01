//! Update checking and warning system
//!
//! This module provides functionality to check for HTTPie updates from the
//! package index and display warnings when newer versions are available.

use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use super::build_channel::BUILD_CHANNEL;
use super::daemons::spawn_daemon;
use crate::Config;

/// URL to fetch latest version information
pub const PACKAGE_INDEX_LINK: &str = "https://packages.httpie.io/latest.json";

/// How often to fetch update information (2 weeks)
pub const FETCH_INTERVAL_WEEKS: i64 = 2;

/// How often to display update warnings (1 week)
pub const WARN_INTERVAL_WEEKS: i64 = 1;

/// Update notification message format
pub const UPDATE_MESSAGE_FORMAT: &str = r#"A new HTTPie release ({last_released_version}) is available.
To see how you can update, please visit https://httpie.io/docs/cli/{installation_method}
"#;

/// Message when already up to date
pub const ALREADY_UP_TO_DATE_MESSAGE: &str = "You are already up-to-date.\n";

/// Version information stored locally
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct VersionInfo {
    pub last_warned_date: Option<String>,
    pub last_fetched_date: Option<String>,
    pub last_released_versions: Option<HashMap<String, String>>,
}

/// Read version info file, returning empty data on any error
fn read_data_error_free(file: &Path) -> VersionInfo {
    match fs::File::open(file) {
        Ok(mut f) => {
            let mut contents = String::new();
            if f.read_to_string(&mut contents).is_ok() {
                serde_json::from_str(&contents).unwrap_or_default()
            } else {
                VersionInfo::default()
            }
        }
        Err(_) => VersionInfo::default(),
    }
}

/// Get the version info file path
fn get_version_info_file() -> Result<PathBuf> {
    Ok(Config::get_version_info_path())
}

/// Fetch update information from the package index
pub fn fetch_updates_internal() -> Result<()> {
    let file = get_version_info_file()?;

    // Ensure parent directory exists
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut data = read_data_error_free(&file);

    // Fetch latest version info with a timeout
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .danger_accept_invalid_certs(true) // Match Python's verify=False
        .build()?;

    let response = client.get(PACKAGE_INDEX_LINK).send()?;
    response.error_for_status_ref()?;

    let latest_versions: HashMap<String, String> = response.json()?;

    // Update version info
    data.last_fetched_date = Some(Utc::now().to_rfc3339());
    data.last_released_versions = Some(latest_versions);

    // Write with lock
    write_with_lockfile(&file, &data)?;

    Ok(())
}

/// Fetch updates, optionally in background (lazy mode)
pub fn fetch_updates(lazy: bool) {
    if lazy {
        let _ = spawn_daemon("fetch_updates");
    } else {
        let _ = fetch_updates_internal();
    }
}

/// Check if we should fetch updates based on last fetch date
pub fn maybe_fetch_updates() {
    // Check if updates are disabled
    if let Ok(config) = Config::load() {
        if config
            .get("disable_update_warnings")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return;
        }
    }

    let file = match get_version_info_file() {
        Ok(f) => f,
        Err(_) => return,
    };

    let data = read_data_error_free(&file);

    if let Some(last_fetched) = data.last_fetched_date {
        if let Ok(last_fetched_date) = DateTime::parse_from_rfc3339(&last_fetched) {
            let current_date = Utc::now();
            let earliest_fetch_date = last_fetched_date + Duration::weeks(FETCH_INTERVAL_WEEKS);
            if current_date < earliest_fetch_date {
                return;
            }
        }
    }

    fetch_updates(true);
}

/// Get the update status message if an update is available
fn get_update_status_internal() -> Result<Option<String>> {
    let file = get_version_info_file()?;

    if !file.exists() {
        return Ok(None);
    }

    let data = read_with_lockfile(&file)?;

    let available_channels = match &data.last_released_versions {
        Some(v) => v,
        None => return Ok(None),
    };

    let last_released_version = match available_channels.get(BUILD_CHANNEL) {
        Some(v) => v,
        None => return Ok(None),
    };

    let current_version = env!("CARGO_PKG_VERSION");

    if !is_version_greater(last_released_version, current_version) {
        return Ok(None);
    }

    let text = UPDATE_MESSAGE_FORMAT
        .replace("{last_released_version}", last_released_version)
        .replace("{installation_method}", BUILD_CHANNEL);

    Ok(Some(text))
}

/// Get update status, returning "already up to date" if no update available
pub fn get_update_status() -> String {
    match get_update_status_internal() {
        Ok(Some(msg)) => msg,
        Ok(None) => ALREADY_UP_TO_DATE_MESSAGE.to_string(),
        Err(_) => ALREADY_UP_TO_DATE_MESSAGE.to_string(),
    }
}

/// Check for updates and display warning if appropriate
pub fn check_updates() -> Result<()> {
    // Check if updates are disabled
    if let Ok(config) = Config::load() {
        if config
            .get("disable_update_warnings")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Ok(());
        }
    }

    let file = get_version_info_file()?;
    let update_status = match get_update_status_internal()? {
        Some(msg) => msg,
        None => return Ok(()),
    };

    // Read version info with lock
    let mut data = read_with_lockfile(&file)?;

    // Check if we should warn based on last warned date
    let current_date = Utc::now();
    if let Some(last_warned) = &data.last_warned_date {
        if let Ok(last_warned_date) = DateTime::parse_from_rfc3339(last_warned) {
            let earliest_warn_date = last_warned_date + Duration::weeks(WARN_INTERVAL_WEEKS);
            if current_date < earliest_warn_date {
                return Ok(());
            }
        }
    }

    // Display warning
    eprintln!("{}", update_status);

    // Update last warned date
    data.last_warned_date = Some(current_date.to_rfc3339());
    write_with_lockfile(&file, &data)?;

    Ok(())
}

/// Compare two version strings (simple semver-style comparison)
fn is_version_greater(version_1: &str, version_2: &str) -> bool {
    fn split_version(version: &str) -> Vec<u32> {
        version
            .split('.')
            .take(3)
            .filter_map(|part| part.parse::<u32>().ok())
            .collect()
    }

    let v1 = split_version(version_1);
    let v2 = split_version(version_2);

    v1 > v2
}

/// Simple file locking using a lockfile in temp directory
fn get_lockfile_path(file: &Path) -> PathBuf {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    file.hash(&mut hasher);
    let hash = hasher.finish();

    std::env::temp_dir().join(format!("httpie_lock_{:x}", hash))
}

/// Read file with locking
fn read_with_lockfile(file: &Path) -> Result<VersionInfo> {
    let lockfile = get_lockfile_path(file);

    // Try to create lockfile atomically
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lockfile)
    {
        Ok(_) => {
            // We got the lock, read the file
            let result = read_data_error_free(file);
            // Release lock
            let _ = fs::remove_file(&lockfile);
            Ok(result)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            // Someone else has the lock, just return empty data
            Ok(VersionInfo::default())
        }
        Err(e) => Err(e.into()),
    }
}

/// Write file with locking
fn write_with_lockfile(file: &Path, data: &VersionInfo) -> Result<()> {
    let lockfile = get_lockfile_path(file);

    // Try to create lockfile atomically
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lockfile)
    {
        Ok(_) => {
            // We got the lock, write the file
            let json = serde_json::to_string_pretty(data)?;
            fs::write(file, json)?;
            // Release lock
            let _ = fs::remove_file(&lockfile);
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            // Someone else has the lock, fail silently
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_version_greater() {
        assert!(is_version_greater("1.2.3", "1.2.2"));
        assert!(is_version_greater("1.3.0", "1.2.9"));
        assert!(is_version_greater("2.0.0", "1.9.9"));
        assert!(!is_version_greater("1.2.2", "1.2.3"));
        assert!(!is_version_greater("1.2.3", "1.2.3"));
    }
}
