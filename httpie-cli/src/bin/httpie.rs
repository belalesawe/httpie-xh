//! HTTPie Manager Binary Entry Point
//!
//! This is the main entry point for the `httpie` command which provides
//! administrative functions like plugin management, session management,
//! and update checking.
//!
//! This command is distinct from `http` and `https` which are used for
//! making HTTP requests.

use clap::Parser;
use std::process::ExitCode;

// We need to import from the library crate
// Since this is a binary in the same package, we use the crate name
use httpie_cli::manager::{dispatch, format_confusion_message, ExitStatus, ManagerArgs};
use httpie_core::internal::{is_daemon_mode, run_daemon_task};

fn main() -> ExitCode {
    // Collect args for confusion checking
    let raw_args: Vec<String> = std::env::args().skip(1).collect();

    // Check if this is daemon mode
    if is_daemon_mode(&raw_args) {
        match run_daemon_task(&raw_args) {
            Ok(code) => return ExitCode::from(code as u8),
            Err(_) => return ExitCode::from(1),
        }
    }

    // Check if this looks like an HTTP request (user confused httpie with http/https)
    if ManagerArgs::looks_like_http_command(&raw_args) {
        eprintln!("{}", format_confusion_message(&raw_args));
        return ExitCode::from(ExitStatus::Error as u8);
    }

    // Try to parse arguments
    let args = match ManagerArgs::try_parse() {
        Ok(args) => args,
        Err(e) => {
            // Check if user tried to use HTTP request syntax
            if ManagerArgs::looks_like_http_command(&raw_args) {
                eprintln!("{}", format_confusion_message(&raw_args));
            } else {
                // Normal clap error (help, version, or invalid args)
                e.print().unwrap_or_else(|_| eprintln!("{}", e));
            }
            return ExitCode::from(ExitStatus::Error as u8);
        }
    };

    // Debug mode: show parsed arguments
    if args.debug {
        eprintln!("Debug: {:?}", args);
    }

    // Dispatch to the appropriate command handler
    let status = dispatch(&args);

    ExitCode::from(status as u8)
}
