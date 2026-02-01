//! Daemon task runner
//!
//! This module handles the execution of daemonized tasks, dispatching
//! to the appropriate handler based on the task ID.

use super::update_warnings;
use anyhow::Result;

/// Check if the given arguments indicate daemon mode
pub fn is_daemon_mode(args: &[String]) -> bool {
    args.contains(&"--daemon".to_string())
}

/// Run a daemonized task
///
/// This function is called when the program is invoked with `--daemon` flag.
/// It dispatches to the appropriate task handler based on the task_id.
pub fn run_daemon_task(args: &[String]) -> Result<i32> {
    let task_id = args
        .first()
        .ok_or_else(|| anyhow::anyhow!("No task ID provided"))?;

    // Suppress all output in daemon mode
    // We don't want the daemon to write to stdout/stderr

    match task_id.as_str() {
        "fetch_updates" => {
            // Suppress any errors
            let _ = update_warnings::fetch_updates_internal();
            Ok(0)
        }
        "check_status" => {
            // This is a test-only task used in Python tests
            // Create a status file to indicate the daemon ran
            let status_file = std::env::temp_dir().join(".httpie-test-daemon-status");
            let _ = std::fs::File::create(status_file);
            Ok(0)
        }
        _ => {
            // Unknown task, but don't fail loudly in daemon mode
            Ok(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_daemon_mode() {
        assert!(is_daemon_mode(&[
            "fetch_updates".to_string(),
            "--daemon".to_string()
        ]));
        assert!(!is_daemon_mode(&["fetch_updates".to_string()]));
        assert!(!is_daemon_mode(&[]));
    }
}
