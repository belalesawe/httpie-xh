/// HTTPie Manager CLI - For managing plugins, sessions, and configuration
///
/// This implements the `httpie` command which is distinct from `http`/`https`.
/// It provides subcommands for:
/// - Plugin management (list built-in plugins)
/// - Session management (list, show, delete, upgrade sessions)
/// - Export CLI args as JSON
///
/// Note: Unlike Python HTTPie, Rust plugins are compiled-in rather than
/// dynamically loaded, so plugin install/uninstall is not supported.

use clap::{Parser, Subcommand};
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "httpie", version, about = "HTTPie Manager - Manage plugins, sessions, and configuration")]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage HTTPie plugins
    Plugins {
        #[command(subcommand)]
        action: PluginCommands,
    },
    /// Manage HTTPie CLI and sessions
    Cli {
        #[command(subcommand)]
        action: CliCommands,
    },
}

#[derive(Subcommand)]
enum PluginCommands {
    /// List installed (built-in) plugins
    List,
    /// Install plugins (not supported in Rust version)
    Install { targets: Vec<String> },
    /// Upgrade plugins (not supported in Rust version)
    Upgrade { targets: Vec<String> },
    /// Uninstall plugins (not supported in Rust version)
    Uninstall { targets: Vec<String> },
}

#[derive(Subcommand)]
enum CliCommands {
    /// Manage HTTPie sessions
    Sessions {
        #[command(subcommand)]
        action: SessionCommands,
    },
    /// Export CLI arguments as JSON
    ExportArgs {
        /// Output format (only json supported)
        #[arg(short, long, default_value = "json")]
        format: String,
    },
    /// Check for updates
    CheckUpdates,
}

#[derive(Subcommand)]
enum SessionCommands {
    /// List all sessions
    List,
    /// Show session details
    Show {
        /// Hostname
        hostname: String,
        /// Session name
        session: String,
    },
    /// Delete a session
    Delete {
        /// Hostname
        hostname: String,
        /// Session name
        session: String,
    },
    /// Upgrade session format
    Upgrade {
        /// Hostname
        hostname: String,
        /// Session name or path
        session: String,
        /// Bind domainless cookies to host
        #[arg(long)]
        bind_cookies: bool,
    },
    /// Upgrade all sessions
    UpgradeAll {
        /// Bind domainless cookies to host
        #[arg(long)]
        bind_cookies: bool,
    },
}

fn main() {
    let args = Args::parse();

    let exit_code = match args.command {
        Commands::Plugins { action } => handle_plugins(action),
        Commands::Cli { action } => handle_cli(action),
    };

    process::exit(exit_code);
}

fn handle_plugins(action: PluginCommands) -> i32 {
    match action {
        PluginCommands::List => {
            println!("Built-in HTTPie plugins:");
            println!("\nAuth plugins:");
            println!("  - httpie.plugins.auth.basic (Basic HTTP Auth)");
            println!("  - httpie.plugins.auth.bearer (Bearer Token Auth)");
            println!("\nNote: The Rust implementation uses built-in plugins compiled into the binary.");
            println!("Dynamic plugin installation is not supported.");
            println!("\nTo add new plugins, they must be implemented in Rust and compiled with the application.");
            0
        }
        PluginCommands::Install { .. } => {
            eprintln!("Error: Plugin installation is not supported in the Rust implementation.");
            eprintln!("Plugins must be built-in and compiled with the application.");
            eprintln!("\nTo request a new plugin, please open an issue on the project repository.");
            1
        }
        PluginCommands::Upgrade { .. } => {
            eprintln!("Error: Plugin upgrade is not supported in the Rust implementation.");
            eprintln!("Plugins are built-in and updated when you update httpie-xh itself.");
            1
        }
        PluginCommands::Uninstall { .. } => {
            eprintln!("Error: Plugin uninstallation is not supported in the Rust implementation.");
            eprintln!("Plugins are built-in and cannot be removed individually.");
            1
        }
    }
}

fn handle_cli(action: CliCommands) -> i32 {
    match action {
        CliCommands::Sessions { action } => handle_sessions(action),
        CliCommands::ExportArgs { format } => {
            if format != "json" {
                eprintln!("Error: Only JSON format is supported");
                return 1;
            }
            export_args_json();
            0
        }
        CliCommands::CheckUpdates => {
            println!("Update checking is not yet implemented.");
            println!("Please check the project repository for the latest version.");
            0
        }
    }
}

fn handle_sessions(action: SessionCommands) -> i32 {
    let config_dir = get_config_dir();
    let sessions_dir = config_dir.join("sessions");

    match action {
        SessionCommands::List => {
            if !sessions_dir.exists() {
                println!("No sessions found. The sessions directory doesn't exist yet.");
                return 0;
            }

            println!("HTTPie sessions:");
            match list_sessions(&sessions_dir) {
                Ok(sessions) => {
                    if sessions.is_empty() {
                        println!("  (none)");
                    } else {
                        for (host, session_list) in sessions {
                            println!("\n{}:", host);
                            for session in session_list {
                                println!("  - {}", session);
                            }
                        }
                    }
                    0
                }
                Err(e) => {
                    eprintln!("Error listing sessions: {}", e);
                    1
                }
            }
        }
        SessionCommands::Show { hostname, session } => {
            let session_path = sessions_dir.join(&hostname).join(format!("{}.json", session));

            if !session_path.exists() {
                eprintln!("Error: Session '{}' @ '{}' not found", session, hostname);
                return 1;
            }

            match fs::read_to_string(&session_path) {
                Ok(content) => {
                    // Pretty-print the JSON
                    match serde_json::from_str::<serde_json::Value>(&content) {
                        Ok(json) => {
                            println!("{}", serde_json::to_string_pretty(&json).unwrap());
                            0
                        }
                        Err(_) => {
                            // If not valid JSON, just print raw content
                            println!("{}", content);
                            0
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error reading session: {}", e);
                    1
                }
            }
        }
        SessionCommands::Delete { hostname, session } => {
            let session_path = sessions_dir.join(&hostname).join(format!("{}.json", session));

            if !session_path.exists() {
                eprintln!("Error: Session '{}' @ '{}' not found", session, hostname);
                return 1;
            }

            match fs::remove_file(&session_path) {
                Ok(_) => {
                    println!("Deleted session '{}' @ '{}'", session, hostname);
                    0
                }
                Err(e) => {
                    eprintln!("Error deleting session: {}", e);
                    1
                }
            }
        }
        SessionCommands::Upgrade { hostname, session, bind_cookies } => {
            eprintln!("Session upgrade is not yet implemented.");
            if bind_cookies {
                eprintln!("Note: --bind-cookies flag was provided but upgrade is not implemented.");
            }
            eprintln!("Session: '{}' @ '{}'", session, hostname);
            1
        }
        SessionCommands::UpgradeAll { bind_cookies } => {
            eprintln!("Session upgrade-all is not yet implemented.");
            if bind_cookies {
                eprintln!("Note: --bind-cookies flag was provided but upgrade is not implemented.");
            }
            1
        }
    }
}

fn list_sessions(sessions_dir: &PathBuf) -> Result<Vec<(String, Vec<String>)>, std::io::Error> {
    let mut result = Vec::new();

    for entry in fs::read_dir(sessions_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let hostname = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();

            let mut sessions = Vec::new();
            for session_entry in fs::read_dir(&path)? {
                let session_entry = session_entry?;
                let session_path = session_entry.path();

                if session_path.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Some(name) = session_path.file_stem().and_then(|n| n.to_str()) {
                        sessions.push(name.to_string());
                    }
                }
            }

            if !sessions.is_empty() {
                result.push((hostname, sessions));
            }
        }
    }

    Ok(result)
}

fn get_config_dir() -> PathBuf {
    // Use directories crate to get platform-specific config directory
    if let Some(proj_dirs) = ProjectDirs::from("", "", "httpie") {
        proj_dirs.config_dir().to_path_buf()
    } else {
        // Fallback to home directory
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join(".httpie")
    }
}

fn export_args_json() {
    // Export the CLI argument definitions as JSON
    // This is a simplified version - full implementation would introspect clap definitions
    let export = serde_json::json!({
        "httpie_version": env!("CARGO_PKG_VERSION"),
        "note": "This is a simplified export from the Rust implementation.",
        "commands": {
            "http": {
                "description": "HTTP client for the API era",
                "options": {
                    "method": "HTTP method (GET, POST, PUT, DELETE, etc.)",
                    "url": "URL to request",
                    "--print": "What to print (H,B,h,b)",
                    "--output": "Save output to file",
                    "--verbose": "Verbose output",
                    "--pretty": "Pretty-print mode",
                    "--compress": "Compress request body",
                    "--chunked": "Use chunked transfer encoding",
                    "--multipart": "Use multipart/form-data",
                    "--response-charset": "Override response charset"
                }
            },
            "httpie": {
                "description": "HTTPie manager for plugins and sessions",
                "subcommands": {
                    "plugins": {
                        "list": "List built-in plugins",
                        "install": "Install plugins (not supported)",
                        "upgrade": "Upgrade plugins (not supported)",
                        "uninstall": "Uninstall plugins (not supported)"
                    },
                    "cli": {
                        "sessions": {
                            "list": "List all sessions",
                            "show": "Show session details",
                            "delete": "Delete a session",
                            "upgrade": "Upgrade session format",
                            "upgrade-all": "Upgrade all sessions"
                        },
                        "export-args": "Export CLI arguments as JSON",
                        "check-updates": "Check for updates"
                    }
                }
            }
        }
    });

    println!("{}", serde_json::to_string_pretty(&export).unwrap());
}
