//! Manager CLI argument definitions using clap derive
//!
//! This module defines the CLI interface for the HTTPie manager command,
//! which handles plugin management, session management, and other administrative tasks.

use clap::{Parser, Subcommand};

/// HTTPie Manager - Administrative interface for HTTPie
///
/// Be aware that you might be looking for http/https commands for sending
/// HTTP requests. This command is only available for managing the HTTPie
/// plugins and the configuration around it.
#[derive(Parser, Debug)]
#[command(name = "httpie")]
#[command(about = "Managing interface for HTTPie")]
#[command(version)]
#[command(propagate_version = true)]
pub struct ManagerArgs {
    /// Prints the exception traceback should one occur, as well as other
    /// information useful for debugging HTTPie itself and for reporting bugs.
    #[arg(long)]
    pub debug: bool,

    /// Prints the exception traceback should one occur.
    #[arg(long)]
    pub traceback: bool,

    /// The manager command to run
    #[command(subcommand)]
    pub command: Option<ManagerCommand>,
}

/// Top-level manager commands
#[derive(Subcommand, Debug, Clone)]
pub enum ManagerCommand {
    /// Manage HTTPie plugins
    Plugins {
        #[command(subcommand)]
        action: PluginAction,
    },
    /// Manage HTTPie for Terminal
    Cli {
        #[command(subcommand)]
        action: CliAction,
    },
}

/// Plugin management actions
#[derive(Subcommand, Debug, Clone)]
pub enum PluginAction {
    /// List all installed HTTPie plugins
    List,
    /// Install the given targets from PyPI or from local paths
    Install {
        /// Targets to install
        #[arg(required = true)]
        targets: Vec<String>,
    },
    /// Upgrade the given plugins
    Upgrade {
        /// Targets to upgrade
        #[arg(required = true)]
        targets: Vec<String>,
    },
    /// Uninstall the given HTTPie plugins
    Uninstall {
        /// Targets to uninstall
        #[arg(required = true)]
        targets: Vec<String>,
    },
}

/// CLI management actions
#[derive(Subcommand, Debug, Clone)]
pub enum CliAction {
    /// Manage HTTPie plugins (alias)
    Plugins {
        #[command(subcommand)]
        action: PluginAction,
    },
    /// Manage HTTPie sessions
    Sessions {
        #[command(subcommand)]
        action: SessionAction,
    },
    /// Export available options for the CLI
    ExportArgs {
        /// Format to export in
        #[arg(short = 'f', long, default_value = "json")]
        format: String,
    },
    /// Check for updates
    CheckUpdates,
}

/// Session management actions
#[derive(Subcommand, Debug, Clone)]
pub enum SessionAction {
    /// Upgrade the given HTTPie session with the latest layout
    Upgrade {
        /// The host this session belongs to
        hostname: String,
        /// The name or path for the session that will be upgraded
        session: String,
        /// Bind domainless cookies to the host that session belongs
        #[arg(long)]
        bind_cookies: bool,
    },
    /// Upgrade all named sessions with the latest layout
    UpgradeAll {
        /// Bind domainless cookies to the host that session belongs
        #[arg(long)]
        bind_cookies: bool,
    },
}

impl ManagerArgs {
    /// Check if the given arguments look like an HTTP request
    /// (i.e., the user confused `httpie` with `http`/`https`)
    pub fn looks_like_http_command(args: &[String]) -> bool {
        if args.is_empty() {
            return false;
        }

        // Check if first arg is a known subcommand
        let known_commands = ["cli", "plugins"];
        if let Some(first) = args.first() {
            if known_commands.contains(&first.to_lowercase().as_str()) {
                return false;
            }

            // Check for URL-like patterns
            if first.contains("://") {
                return true;
            }

            // Check for domain-like patterns (contains a dot and no colon at start)
            if first.contains('.') && !first.starts_with(':') {
                return true;
            }

            // Check for HTTP methods
            let http_methods = ["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];
            if http_methods.contains(&first.to_uppercase().as_str()) {
                return true;
            }

            // Check for localhost patterns
            if first.starts_with("localhost") || first.starts_with("127.0.0.1") {
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_looks_like_http_command_url() {
        assert!(ManagerArgs::looks_like_http_command(&[
            "https://example.com".to_string()
        ]));
        assert!(ManagerArgs::looks_like_http_command(&[
            "http://example.com".to_string()
        ]));
    }

    #[test]
    fn test_looks_like_http_command_domain() {
        assert!(ManagerArgs::looks_like_http_command(&[
            "pie.dev/get".to_string()
        ]));
        assert!(ManagerArgs::looks_like_http_command(&[
            "example.com".to_string()
        ]));
    }

    #[test]
    fn test_looks_like_http_command_method() {
        assert!(ManagerArgs::looks_like_http_command(&[
            "GET".to_string(),
            "example.com".to_string()
        ]));
        assert!(ManagerArgs::looks_like_http_command(&[
            "POST".to_string(),
            "example.com".to_string()
        ]));
        assert!(ManagerArgs::looks_like_http_command(&[
            "DELETE".to_string(),
            "localhost:8000/delete".to_string()
        ]));
    }

    #[test]
    fn test_looks_like_http_command_localhost() {
        assert!(ManagerArgs::looks_like_http_command(&[
            "localhost:8000".to_string()
        ]));
        assert!(ManagerArgs::looks_like_http_command(&[
            "127.0.0.1:8000".to_string()
        ]));
    }

    #[test]
    fn test_not_looks_like_http_command() {
        assert!(!ManagerArgs::looks_like_http_command(&[
            "plugins".to_string()
        ]));
        assert!(!ManagerArgs::looks_like_http_command(&["cli".to_string()]));
        assert!(!ManagerArgs::looks_like_http_command(&[]));
    }
}
