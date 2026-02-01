//! Internal utilities for HTTPie
//!
//! This module provides internal infrastructure for HTTPie including:
//! - Update checking and warning system
//! - Background daemon/task spawning
//! - Build channel detection
//! - Daemon task runner

pub mod build_channel;
pub mod daemon_runner;
pub mod daemons;
pub mod update_warnings;

pub use build_channel::BUILD_CHANNEL;
pub use daemon_runner::{is_daemon_mode, run_daemon_task};
pub use daemons::spawn_daemon;
pub use update_warnings::{
    check_updates, fetch_updates, get_update_status, maybe_fetch_updates,
};
