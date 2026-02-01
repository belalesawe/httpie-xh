//! Session management commands
//!
//! This module implements the session upgrade commands:
//! - `httpie cli sessions upgrade HOSTNAME SESSION` - Upgrade a single session
//! - `httpie cli sessions upgrade-all` - Upgrade all sessions

use httpie_core::sessions::{
    get_session_path, get_sessions_dir,
    legacy::{apply_fixes, is_version_greater},
    Session,
};

use super::core::ExitStatus;

/// Upgrade a single session
///
/// # Arguments
/// * `hostname` - The hostname for the session
/// * `session_name` - The name of the session file (without .json extension)
/// * `bind_cookies` - Whether to bind domainless cookies to the hostname
/// * `debug` - Whether to show debug information
pub fn upgrade_session(
    hostname: &str,
    session_name: &str,
    bind_cookies: bool,
    debug: bool,
) -> ExitStatus {
    if debug {
        eprintln!(
            "Debug: Upgrading session '{}' @ '{}'",
            session_name, hostname
        );
        eprintln!("Debug: bind_cookies = {}", bind_cookies);
    }

    // Get session path
    let session_path = match get_session_path(hostname, session_name) {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error: Failed to get session path: {}", e);
            return ExitStatus::Error;
        }
    };

    // Check if session exists
    if !session_path.exists() {
        eprintln!("Error: '{}' @ '{}' does not exist.", session_name, hostname);
        return ExitStatus::Error;
    }

    // Load session
    let mut session = match Session::load(&session_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: Failed to load session: {}", e);
            return ExitStatus::Error;
        }
    };

    let current_version = env!("CARGO_PKG_VERSION");

    // Check if session needs upgrading
    if !is_version_greater(current_version, session.version())
        && session.version() == current_version
    {
        println!("'{}' @ '{}' is already up to date.", session_name, hostname);
        return ExitStatus::Success;
    }

    if debug {
        eprintln!("Debug: Session version: {}", session.version());
        eprintln!("Debug: Current version: {}", current_version);
    }

    // Apply fixes
    let applied_fixes = apply_fixes(&mut session, hostname, bind_cookies, current_version);

    if applied_fixes.is_empty() && session.version() != current_version {
        // Version bump only
        if let Err(e) = session.save(&session_path, true) {
            eprintln!("Error: Failed to save session: {}", e);
            return ExitStatus::Error;
        }
        println!(
            "Upgraded '{}' @ '{}' to v{}",
            session_name, hostname, current_version
        );
        return ExitStatus::Success;
    }

    if applied_fixes.is_empty() {
        println!("'{}' @ '{}' is already up to date.", session_name, hostname);
        return ExitStatus::Success;
    }

    // Save upgraded session
    if let Err(e) = session.save(&session_path, true) {
        eprintln!("Error: Failed to save session: {}", e);
        return ExitStatus::Error;
    }

    if debug {
        eprintln!("Debug: Applied fixes: {:?}", applied_fixes);
    }

    println!(
        "Upgraded '{}' @ '{}' to v{}",
        session_name, hostname, current_version
    );
    ExitStatus::Success
}

/// Upgrade all sessions in the config directory
///
/// # Arguments
/// * `bind_cookies` - Whether to bind domainless cookies to their hostnames
/// * `debug` - Whether to show debug information
pub fn upgrade_all_sessions(bind_cookies: bool, debug: bool) -> ExitStatus {
    if debug {
        eprintln!("Debug: Upgrading all sessions");
        eprintln!("Debug: bind_cookies = {}", bind_cookies);
    }

    // Get sessions directory
    let sessions_dir = match get_sessions_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("Error: Failed to get sessions directory: {}", e);
            return ExitStatus::Error;
        }
    };

    if debug {
        eprintln!("Debug: Sessions directory: {}", sessions_dir.display());
    }

    // Check if sessions directory exists
    if !sessions_dir.exists() {
        println!("No sessions directory found.");
        return ExitStatus::Success;
    }

    let mut overall_status = ExitStatus::Success;
    let mut session_count = 0;

    // Iterate through host directories
    let host_dirs = match std::fs::read_dir(&sessions_dir) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Error: Failed to read sessions directory: {}", e);
            return ExitStatus::Error;
        }
    };

    for host_dir_entry in host_dirs {
        let host_dir_entry = match host_dir_entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("Warning: Failed to read directory entry: {}", e);
                continue;
            }
        };

        let host_path = host_dir_entry.path();

        if !host_path.is_dir() {
            continue;
        }

        let hostname = match host_path.file_name() {
            Some(name) => name.to_string_lossy().to_string(),
            None => continue,
        };

        if debug {
            eprintln!("Debug: Processing host: {}", hostname);
        }

        // Iterate through session files in this host directory
        let session_files = match std::fs::read_dir(&host_path) {
            Ok(entries) => entries,
            Err(e) => {
                eprintln!("Warning: Failed to read host directory {}: {}", hostname, e);
                continue;
            }
        };

        for session_file_entry in session_files {
            let session_file_entry = match session_file_entry {
                Ok(entry) => entry,
                Err(e) => {
                    eprintln!("Warning: Failed to read file entry: {}", e);
                    continue;
                }
            };

            let session_path = session_file_entry.path();

            if session_path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }

            let session_name = match session_path.file_stem() {
                Some(name) => name.to_string_lossy().to_string(),
                None => continue,
            };

            if debug {
                eprintln!("Debug: Processing session: {} @ {}", session_name, hostname);
            }

            session_count += 1;

            // Upgrade this session
            let status = upgrade_session(&hostname, &session_name, bind_cookies, debug);

            if status != ExitStatus::Success {
                overall_status = ExitStatus::Error;
            }
        }
    }

    if session_count == 0 {
        println!("No sessions found to upgrade.");
    }

    overall_status
}
