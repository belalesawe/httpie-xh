//! Core dispatch logic for manager commands
//!
//! This module handles the routing of manager commands to their respective
//! implementations and provides error messaging.

use crate::manager::cli::{CliAction, ManagerArgs, ManagerCommand, PluginAction};
use crate::manager::plugins;

/// Message shown when user invokes `httpie` with HTTP request-like arguments
pub const MSG_COMMAND_CONFUSION: &str = r#"This command is only for managing HTTPie plugins.
To send a request, please use the http/https commands:

  $ http {args}

  $ https {args}
"#;

/// Message shown when no subcommand is provided
pub const MSG_NAKED_INVOCATION: &str = r#"Please specify one of these: 'cli', 'plugins'

This command is only for managing HTTPie plugins.
To send a request, please use the http/https commands:

  $ http POST pie.dev/post hello=world

  $ https POST pie.dev/post hello=world
"#;

/// Exit status codes matching Python HTTPie behavior
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ExitStatus {
    Success = 0,
    Error = 1,
    NetworkError = 2,
    ProtocolError = 3,
    CtrlC = 130,
}

impl From<ExitStatus> for i32 {
    fn from(status: ExitStatus) -> Self {
        status as i32
    }
}

/// Dispatch the manager command to the appropriate handler
pub fn dispatch(args: &ManagerArgs) -> ExitStatus {
    match &args.command {
        None => {
            eprintln!("{}", MSG_NAKED_INVOCATION);
            ExitStatus::Error
        }
        Some(cmd) => dispatch_command(cmd, args.debug),
    }
}

/// Dispatch a specific command
fn dispatch_command(command: &ManagerCommand, debug: bool) -> ExitStatus {
    match command {
        ManagerCommand::Plugins { action } => dispatch_plugin_action(action, debug),
        ManagerCommand::Cli { action } => dispatch_cli_action(action, debug),
    }
}

/// Dispatch plugin-related actions
fn dispatch_plugin_action(action: &PluginAction, debug: bool) -> ExitStatus {
    match action {
        PluginAction::List => plugins::list_plugins(debug),
        PluginAction::Install { targets } => plugins::install_plugins(targets, debug),
        PluginAction::Upgrade { targets } => plugins::upgrade_plugins(targets, debug),
        PluginAction::Uninstall { targets } => plugins::uninstall_plugins(targets, debug),
    }
}

/// Dispatch CLI subcommand actions
fn dispatch_cli_action(action: &CliAction, debug: bool) -> ExitStatus {
    match action {
        CliAction::Plugins { action } => dispatch_plugin_action(action, debug),
        CliAction::Sessions { action: _action } => {
            // Session management will be implemented in a future task
            eprintln!("Session management is not yet implemented in the Rust version.");
            eprintln!("Session commands will be available in a future release.");
            ExitStatus::Error
        }
        CliAction::ExportArgs { format: _format } => {
            // Export args will be implemented in a future task
            eprintln!("Export-args is not yet implemented in the Rust version.");
            ExitStatus::Error
        }
        CliAction::CheckUpdates => {
            // Update check will be implemented in a future task
            eprintln!("Update checking is not yet implemented in the Rust version.");
            ExitStatus::Error
        }
    }
}

/// Generate the command confusion error message with the given arguments
pub fn format_confusion_message(args: &[String]) -> String {
    MSG_COMMAND_CONFUSION.replace("{args}", &args.join(" "))
}
