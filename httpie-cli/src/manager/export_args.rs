//! Export CLI arguments command
//!
//! This module implements the `httpie cli export-args` command which
//! exports the CLI schema in various formats (primarily JSON).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::core::ExitStatus;

/// Schema for a CLI option/argument
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionSchema {
    /// The long form of the option (e.g., "--help")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long: Option<String>,

    /// The short form of the option (e.g., "-h")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<String>,

    /// Description of what the option does
    pub description: String,

    /// Whether this option takes a value
    pub takes_value: bool,

    /// Whether this option is required
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,

    /// Default value if any
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// Complete CLI schema export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliSchema {
    /// Version of HTTPie
    pub version: String,

    /// Options/arguments schema
    pub options: HashMap<String, OptionSchema>,
}

/// Execute the export-args command
///
/// This exports the CLI schema in the requested format.
///
/// # Arguments
/// * `format` - Output format (currently only "json" is supported)
/// * `debug` - Whether to show debug information
///
/// # Returns
/// Exit status indicating success or failure
pub fn export_args_command(format: &str, debug: bool) -> ExitStatus {
    if debug {
        eprintln!("Debug: Running export-args command");
        eprintln!("Debug: Format: {}", format);
    }

    match format {
        "json" => {
            let schema = build_cli_schema();
            match serde_json::to_string_pretty(&schema) {
                Ok(json) => {
                    println!("{}", json);
                    ExitStatus::Success
                }
                Err(e) => {
                    eprintln!("Error: Failed to serialize schema: {}", e);
                    ExitStatus::Error
                }
            }
        }
        _ => {
            eprintln!("Error: Unexpected format value: {}", format);
            eprintln!("Supported formats: json");
            ExitStatus::Error
        }
    }
}

/// Build the CLI schema
///
/// This creates a representation of all available CLI options
/// and their properties. This is useful for tooling integration
/// and editor plugins.
fn build_cli_schema() -> CliSchema {
    let mut options = HashMap::new();

    // Add common options
    // Note: This is a simplified implementation. In a complete implementation,
    // we would introspect the actual clap definitions.

    options.insert(
        "method".to_string(),
        OptionSchema {
            long: None,
            short: None,
            description: "HTTP method (GET, POST, PUT, DELETE, etc.)".to_string(),
            takes_value: true,
            required: None,
            default: Some("GET".to_string()),
        },
    );

    options.insert(
        "url".to_string(),
        OptionSchema {
            long: None,
            short: None,
            description: "URL to request".to_string(),
            takes_value: true,
            required: Some(true),
            default: None,
        },
    );

    options.insert(
        "json".to_string(),
        OptionSchema {
            long: Some("--json".to_string()),
            short: Some("-j".to_string()),
            description: "Send data as JSON".to_string(),
            takes_value: false,
            required: None,
            default: None,
        },
    );

    options.insert(
        "form".to_string(),
        OptionSchema {
            long: Some("--form".to_string()),
            short: Some("-f".to_string()),
            description: "Send data as form fields".to_string(),
            takes_value: false,
            required: None,
            default: None,
        },
    );

    options.insert(
        "verbose".to_string(),
        OptionSchema {
            long: Some("--verbose".to_string()),
            short: Some("-v".to_string()),
            description: "Verbose output".to_string(),
            takes_value: false,
            required: None,
            default: None,
        },
    );

    options.insert(
        "headers".to_string(),
        OptionSchema {
            long: Some("--headers".to_string()),
            short: Some("-h".to_string()),
            description: "Print only headers".to_string(),
            takes_value: false,
            required: None,
            default: None,
        },
    );

    options.insert(
        "body".to_string(),
        OptionSchema {
            long: Some("--body".to_string()),
            short: Some("-b".to_string()),
            description: "Print only body".to_string(),
            takes_value: false,
            required: None,
            default: None,
        },
    );

    options.insert(
        "download".to_string(),
        OptionSchema {
            long: Some("--download".to_string()),
            short: Some("-d".to_string()),
            description: "Download mode".to_string(),
            takes_value: false,
            required: None,
            default: None,
        },
    );

    options.insert(
        "output".to_string(),
        OptionSchema {
            long: Some("--output".to_string()),
            short: Some("-o".to_string()),
            description: "Output file".to_string(),
            takes_value: true,
            required: None,
            default: None,
        },
    );

    options.insert(
        "auth".to_string(),
        OptionSchema {
            long: Some("--auth".to_string()),
            short: Some("-a".to_string()),
            description: "Authentication (username:password)".to_string(),
            takes_value: true,
            required: None,
            default: None,
        },
    );

    options.insert(
        "verify".to_string(),
        OptionSchema {
            long: Some("--verify".to_string()),
            short: None,
            description: "Verify SSL certificates".to_string(),
            takes_value: true,
            required: None,
            default: Some("yes".to_string()),
        },
    );

    options.insert(
        "timeout".to_string(),
        OptionSchema {
            long: Some("--timeout".to_string()),
            short: None,
            description: "Request timeout in seconds".to_string(),
            takes_value: true,
            required: None,
            default: Some("30".to_string()),
        },
    );

    CliSchema {
        version: env!("CARGO_PKG_VERSION").to_string(),
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_cli_schema() {
        let schema = build_cli_schema();
        assert!(!schema.version.is_empty());
        assert!(!schema.options.is_empty());
        assert!(schema.options.contains_key("method"));
        assert!(schema.options.contains_key("url"));
    }

    #[test]
    fn test_schema_serialization() {
        let schema = build_cli_schema();
        let json = serde_json::to_string(&schema);
        assert!(json.is_ok());
    }
}
