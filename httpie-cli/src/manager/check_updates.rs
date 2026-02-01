//! Check for updates command
//!
//! This module implements the `httpie cli check-updates` command which
//! fetches the latest version information and displays update status.

use httpie_core::internal::{fetch_updates, get_update_status};

use super::core::ExitStatus;

/// Execute the check-updates command
///
/// This command:
/// 1. Fetches latest version information from the package index (non-lazy)
/// 2. Compares with current version
/// 3. Displays update status message
///
/// # Arguments
/// * `debug` - Whether to show debug information
///
/// # Returns
/// Exit status indicating success or failure
pub fn check_updates_command(debug: bool) -> ExitStatus {
    if debug {
        eprintln!("Debug: Running check-updates command");
        eprintln!("Debug: Current version: {}", env!("CARGO_PKG_VERSION"));
    }

    // Fetch updates synchronously (not lazy/background)
    fetch_updates(false);

    if debug {
        eprintln!("Debug: Fetched latest version information");
    }

    // Get and display update status
    let status = get_update_status();
    print!("{}", status);

    ExitStatus::Success
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_version_constant() {
        // Ensure version is set
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
        // Should be semver-like
        assert!(env!("CARGO_PKG_VERSION").contains('.'));
    }
}
