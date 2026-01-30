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
use serde_json::Value;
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
            upgrade_session(&hostname, &session, bind_cookies)
        }
        SessionCommands::UpgradeAll { bind_cookies } => {
            upgrade_all_sessions(bind_cookies)
        }
    }
}

/// Current HTTPie version for session metadata
const HTTPIE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version comparisons for applying session fixers
fn is_version_greater(version: &str, other: &str) -> bool {
    // Simple version comparison - compares major.minor.patch
    let parse_version = |v: &str| -> (u32, u32, u32) {
        let parts: Vec<&str> = v.split('.').collect();
        let major = parts.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
        let minor = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        let patch = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
        (major, minor, patch)
    };

    parse_version(version) > parse_version(other)
}

/// Apply v3.1.0 cookie format fixer
fn fix_v3_1_0_cookies(session: &mut Value, hostname: &str, bind_cookies: bool) -> bool {
    let mut changed = false;

    if let Some(cookies) = session.get_mut("cookies") {
        // Check if using old dict format
        if cookies.is_object() {
            let old_cookies = cookies.as_object().unwrap().clone();
            let mut new_cookies = Vec::new();

            for (name, mut value) in old_cookies {
                if let Some(obj) = value.as_object_mut() {
                    obj.insert("name".to_string(), Value::String(name));

                    // Handle empty domain - security issue
                    if let Some(domain) = obj.get("domain") {
                        if domain.as_str().unwrap_or("") == "" {
                            if bind_cookies {
                                obj.insert("domain".to_string(), Value::String(hostname.to_string()));
                            } else {
                                // Mark as explicitly none for compatibility
                                if let Some(rest) = obj.get_mut("_rest").and_then(|r| r.as_object_mut()) {
                                    rest.insert("is_explicit_none".to_string(), Value::Bool(true));
                                } else {
                                    let mut rest = serde_json::Map::new();
                                    rest.insert("is_explicit_none".to_string(), Value::Bool(true));
                                    obj.insert("_rest".to_string(), Value::Object(rest));
                                }
                            }
                        }
                    }

                    new_cookies.push(value);
                }
            }

            *cookies = Value::Array(new_cookies);
            changed = true;
        }
    }

    changed
}

/// Apply v3.2.0 header format fixer
fn fix_v3_2_0_headers(session: &mut Value) -> bool {
    let mut changed = false;

    if let Some(headers) = session.get_mut("headers") {
        // Check if using old dict format
        if headers.is_object() {
            let old_headers = headers.as_object().unwrap().clone();
            let mut new_headers = Vec::new();

            for (name, value) in old_headers {
                new_headers.push(serde_json::json!({
                    "name": name,
                    "value": value
                }));
            }

            *headers = Value::Array(new_headers);
            changed = true;
        }
    }

    changed
}

/// Upgrade a single session file
fn upgrade_session(hostname: &str, session_name: &str, bind_cookies: bool) -> i32 {
    let config_dir = get_config_dir();
    let session_path = config_dir
        .join("sessions")
        .join(hostname)
        .join(format!("{}.json", session_name));

    if !session_path.exists() {
        eprintln!("Error: Session '{}' @ '{}' does not exist.", session_name, hostname);
        return 1;
    }

    // Read the session file
    let contents = match fs::read_to_string(&session_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading session: {}", e);
            return 1;
        }
    };

    // Parse as JSON
    let mut session: Value = match serde_json::from_str(&contents) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error parsing session JSON: {}", e);
            return 1;
        }
    };

    // Get current version from __meta__
    let current_version = session
        .get("__meta__")
        .and_then(|m| m.get("httpie"))
        .and_then(|v| v.as_str())
        .unwrap_or("0.0.0")
        .to_string(); // Clone the string to avoid borrow issues

    // Apply fixers for versions greater than current
    let mut changed = false;

    // v3.1.0 cookie format fixer
    if is_version_greater("3.1.0", &current_version) {
        if fix_v3_1_0_cookies(&mut session, hostname, bind_cookies) {
            changed = true;
        }
    }

    // v3.2.0 header format fixer
    if is_version_greater("3.2.0", &current_version) {
        if fix_v3_2_0_headers(&mut session) {
            changed = true;
        }
    }

    if !changed {
        println!("'{}' @ '{}' is already up to date.", session_name, hostname);
        return 0;
    }

    // Update version in __meta__
    if let Some(meta) = session.get_mut("__meta__") {
        if let Some(obj) = meta.as_object_mut() {
            obj.insert("httpie".to_string(), Value::String(HTTPIE_VERSION.to_string()));
        }
    } else {
        let mut meta = serde_json::Map::new();
        meta.insert("httpie".to_string(), Value::String(HTTPIE_VERSION.to_string()));
        meta.insert("help".to_string(), Value::String("https://httpie.io/docs#sessions".to_string()));
        meta.insert("about".to_string(), Value::String("HTTPie session file".to_string()));
        session.as_object_mut().unwrap().insert("__meta__".to_string(), Value::Object(meta));
    }

    // Save the upgraded session
    let json_string = match serde_json::to_string_pretty(&session) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error serializing session: {}", e);
            return 1;
        }
    };

    if let Err(e) = fs::write(&session_path, json_string + "\n") {
        eprintln!("Error writing session: {}", e);
        return 1;
    }

    println!("Upgraded '{}' @ '{}' to v{}", session_name, hostname, HTTPIE_VERSION);
    0
}

/// Upgrade all sessions
fn upgrade_all_sessions(bind_cookies: bool) -> i32 {
    let config_dir = get_config_dir();
    let sessions_dir = config_dir.join("sessions");

    if !sessions_dir.exists() {
        println!("No sessions directory found.");
        return 0;
    }

    let mut exit_code = 0;

    // Iterate through all host directories
    let hosts = match fs::read_dir(&sessions_dir) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Error reading sessions directory: {}", e);
            return 1;
        }
    };

    for host_entry in hosts {
        let host_entry = match host_entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let host_path = host_entry.path();
        if !host_path.is_dir() {
            continue;
        }

        let hostname = host_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        // Iterate through all session files in this host directory
        let sessions = match fs::read_dir(&host_path) {
            Ok(s) => s,
            Err(_) => continue,
        };

        for session_entry in sessions {
            let session_entry = match session_entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            let session_path = session_entry.path();
            if session_path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }

            let session_name = session_path
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();

            let result = upgrade_session(&hostname, &session_name, bind_cookies);
            if result != 0 {
                exit_code = result;
            }
        }
    }

    exit_code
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
