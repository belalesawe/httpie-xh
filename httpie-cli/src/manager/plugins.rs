//! Plugin management implementation
//!
//! This module handles listing, installing, upgrading, and uninstalling plugins.
//! Note that the Rust implementation differs from Python's pip-based approach:
//! - Plugins are built-in and compiled into the binary
//! - External plugin installation via pip is not supported
//! - The listing shows built-in plugins with their information

use crate::manager::core::ExitStatus;

/// Information about a built-in plugin
#[derive(Debug, Clone)]
pub struct BuiltinPlugin {
    /// Plugin name
    pub name: &'static str,
    /// Plugin version (same as httpie-cli version)
    pub version: &'static str,
    /// Plugin description
    pub description: &'static str,
    /// Entry point group (e.g., "httpie.plugins.auth.v1")
    pub entry_point_group: &'static str,
    /// Entry point name within the group
    pub entry_point_name: &'static str,
}

/// Get the list of built-in plugins
fn get_builtin_plugins() -> Vec<BuiltinPlugin> {
    let version = env!("CARGO_PKG_VERSION");

    vec![
        // Authentication plugins
        BuiltinPlugin {
            name: "httpie-builtin",
            version,
            description: "Built-in HTTPie authentication and formatting plugins",
            entry_point_group: "httpie.plugins.auth.v1",
            entry_point_name: "basic",
        },
        BuiltinPlugin {
            name: "httpie-builtin",
            version,
            description: "Built-in HTTPie authentication and formatting plugins",
            entry_point_group: "httpie.plugins.auth.v1",
            entry_point_name: "digest",
        },
        BuiltinPlugin {
            name: "httpie-builtin",
            version,
            description: "Built-in HTTPie authentication and formatting plugins",
            entry_point_group: "httpie.plugins.auth.v1",
            entry_point_name: "bearer",
        },
        // Formatter plugins
        BuiltinPlugin {
            name: "httpie-builtin",
            version,
            description: "Built-in HTTPie authentication and formatting plugins",
            entry_point_group: "httpie.plugins.formatter.v1",
            entry_point_name: "headers",
        },
        BuiltinPlugin {
            name: "httpie-builtin",
            version,
            description: "Built-in HTTPie authentication and formatting plugins",
            entry_point_group: "httpie.plugins.formatter.v1",
            entry_point_name: "json",
        },
        BuiltinPlugin {
            name: "httpie-builtin",
            version,
            description: "Built-in HTTPie authentication and formatting plugins",
            entry_point_group: "httpie.plugins.formatter.v1",
            entry_point_name: "colors",
        },
    ]
}

/// List all installed/available plugins
///
/// In the Rust implementation, this lists built-in plugins that are
/// compiled into the binary.
pub fn list_plugins(_debug: bool) -> ExitStatus {
    let plugins = get_builtin_plugins();

    // Group plugins by package name
    use std::collections::HashMap;
    let mut grouped: HashMap<&str, Vec<&BuiltinPlugin>> = HashMap::new();

    for plugin in &plugins {
        grouped.entry(plugin.name).or_default().push(plugin);
    }

    // Print each package and its entry points
    for (package_name, package_plugins) in &grouped {
        // Print package name and version
        if let Some(first) = package_plugins.first() {
            println!("{} ({})", package_name, first.version);
        }

        // Print entry points sorted by group then name
        let mut entry_points: Vec<_> = package_plugins
            .iter()
            .map(|p| (p.entry_point_group, p.entry_point_name))
            .collect();
        entry_points.sort();

        for (group, name) in entry_points {
            println!("  {} ({})", name, group);
        }
    }

    ExitStatus::Success
}

/// Install plugins (stub implementation)
///
/// The Rust implementation does not support pip-based plugin installation.
/// Instead, plugins must be compiled into the binary.
pub fn install_plugins(targets: &[String], _debug: bool) -> ExitStatus {
    eprintln!("Plugin installation is not supported in the Rust version of HTTPie.");
    eprintln!();
    eprintln!("The Rust implementation uses built-in plugins compiled into the binary.");
    eprintln!("External plugin installation via pip is not available.");
    eprintln!();
    eprintln!("Requested targets: {}", targets.join(", "));
    eprintln!();
    eprintln!("To add new functionality, consider:");
    eprintln!("  1. Using a Python HTTPie installation for pip-based plugins");
    eprintln!("  2. Contributing the plugin to the httpie-xh project");

    ExitStatus::Error
}

/// Upgrade plugins (stub implementation)
///
/// The Rust implementation does not support pip-based plugin management.
pub fn upgrade_plugins(targets: &[String], _debug: bool) -> ExitStatus {
    eprintln!("Plugin upgrade is not supported in the Rust version of HTTPie.");
    eprintln!();
    eprintln!("The Rust implementation uses built-in plugins compiled into the binary.");
    eprintln!("To upgrade HTTPie functionality, update the httpie-xh package itself.");
    eprintln!();
    eprintln!("Requested targets: {}", targets.join(", "));

    ExitStatus::Error
}

/// Uninstall plugins (stub implementation)
///
/// The Rust implementation does not support pip-based plugin management.
pub fn uninstall_plugins(targets: &[String], _debug: bool) -> ExitStatus {
    eprintln!("Plugin uninstallation is not supported in the Rust version of HTTPie.");
    eprintln!();
    eprintln!("The Rust implementation uses built-in plugins compiled into the binary.");
    eprintln!("Built-in plugins cannot be uninstalled.");
    eprintln!();
    eprintln!("Requested targets: {}", targets.join(", "));

    ExitStatus::Error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_plugins_not_empty() {
        let plugins = get_builtin_plugins();
        assert!(!plugins.is_empty());
    }

    #[test]
    fn test_builtin_plugins_have_auth() {
        let plugins = get_builtin_plugins();
        let has_auth = plugins.iter().any(|p| p.entry_point_group.contains("auth"));
        assert!(has_auth);
    }

    #[test]
    fn test_builtin_plugins_have_formatter() {
        let plugins = get_builtin_plugins();
        let has_formatter = plugins
            .iter()
            .any(|p| p.entry_point_group.contains("formatter"));
        assert!(has_formatter);
    }
}
