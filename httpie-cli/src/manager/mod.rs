//! HTTPie Manager Module
//!
//! This module provides the administrative interface for HTTPie, including:
//! - Plugin management (list, install, upgrade, uninstall)
//! - Session management (upgrade, upgrade-all)
//! - Export functionality (export-args)
//! - Update checking
//!
//! The manager is accessed via the `httpie` command, distinct from
//! the `http`/`https` commands used for making HTTP requests.

pub mod check_updates;
pub mod cli;
pub mod core;
pub mod export_args;
pub mod plugins;
pub mod sessions;

pub use cli::{CliAction, ManagerArgs, ManagerCommand, PluginAction, SessionAction};
pub use core::{dispatch, format_confusion_message, ExitStatus};
