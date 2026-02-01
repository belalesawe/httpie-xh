//! Color and terminal handling module
//!
//! This module handles platform-specific terminal color support,
//! particularly for Windows console compatibility.

use std::io::{self, IsTerminal};
use std::str::FromStr;

/// Check if colors should be enabled for the given output
///
/// This considers:
/// - Whether the output is a TTY
/// - Windows console capabilities
/// - User color preferences (from flags)
pub fn should_enable_colors(
    is_stdout: bool,
    pretty_mode: PrettyMode,
    color_mode: ColorMode,
) -> bool {
    // If user explicitly set color mode, respect it
    match color_mode {
        ColorMode::Always => return true,
        ColorMode::Never => return false,
        ColorMode::Auto => {
            // Continue with auto-detection
        }
    }

    // Check if output is a TTY
    let is_tty = if is_stdout {
        io::stdout().is_terminal()
    } else {
        io::stderr().is_terminal()
    };

    if !is_tty {
        return false;
    }

    // On Windows, we need to enable ANSI support
    #[cfg(target_os = "windows")]
    {
        // Try to enable ANSI color support on Windows
        // This works on Windows 10+ with virtual terminal sequences enabled
        enable_windows_ansi_support();
    }

    // Check pretty mode
    matches!(pretty_mode, PrettyMode::All | PrettyMode::Colors)
}

/// Enable ANSI color support on Windows
///
/// Windows 10 and later support ANSI escape sequences if the console
/// is configured with ENABLE_VIRTUAL_TERMINAL_PROCESSING.
#[cfg(target_os = "windows")]
#[allow(dead_code)]
fn enable_windows_ansi_support() {
    // crossterm handles this automatically when we use it
    // We just need to make sure we're using crossterm for output
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
fn enable_windows_ansi_support() {
    // No-op on non-Windows platforms
}

/// Check if output to a file with colors is allowed
///
/// On Windows, writing colorized output to files is not recommended
/// as it may include ANSI escape codes that won't render properly.
pub fn validate_output_file_colors(
    output_file: Option<&std::path::Path>,
    pretty_mode: PrettyMode,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if output_file.is_some() && matches!(pretty_mode, PrettyMode::All) {
            return Err("Colorized output to a file is not supported on Windows. \
                 Use --pretty=format to disable colors when using --output."
                .to_string());
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        // No restrictions on non-Windows platforms
        let _ = (output_file, pretty_mode);
    }

    Ok(())
}

/// Pretty print mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrettyMode {
    /// No formatting
    None,
    /// All formatting (colors + indentation)
    All,
    /// Only colors
    Colors,
    /// Only formatting (indentation, no colors)
    Format,
}

impl FromStr for PrettyMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "none" => Ok(Self::None),
            "all" => Ok(Self::All),
            "colors" => Ok(Self::Colors),
            "format" => Ok(Self::Format),
            _ => Err(format!("Invalid pretty mode: {}", s)),
        }
    }
}

/// Color output mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    /// Auto-detect based on TTY
    Auto,
    /// Always use colors
    Always,
    /// Never use colors
    Never,
}

impl FromStr for ColorMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "always" => Ok(Self::Always),
            "never" => Ok(Self::Never),
            _ => Err(format!("Invalid color mode: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pretty_mode_from_str() {
        assert_eq!("none".parse::<PrettyMode>().unwrap(), PrettyMode::None);
        assert_eq!("all".parse::<PrettyMode>().unwrap(), PrettyMode::All);
        assert_eq!("colors".parse::<PrettyMode>().unwrap(), PrettyMode::Colors);
        assert_eq!("format".parse::<PrettyMode>().unwrap(), PrettyMode::Format);
        assert!("invalid".parse::<PrettyMode>().is_err());
    }

    #[test]
    fn test_color_mode_from_str() {
        assert_eq!("auto".parse::<ColorMode>().unwrap(), ColorMode::Auto);
        assert_eq!("always".parse::<ColorMode>().unwrap(), ColorMode::Always);
        assert_eq!("never".parse::<ColorMode>().unwrap(), ColorMode::Never);
        assert!("invalid".parse::<ColorMode>().is_err());
    }

    #[test]
    fn test_should_enable_colors_never() {
        // Never mode should always return false
        assert!(!should_enable_colors(
            true,
            PrettyMode::All,
            ColorMode::Never
        ));
    }

    #[test]
    fn test_should_enable_colors_always() {
        // Always mode should always return true
        assert!(should_enable_colors(
            true,
            PrettyMode::All,
            ColorMode::Always
        ));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_validate_output_file_colors_windows() {
        use std::path::Path;

        // Should error on Windows with --pretty=all and --output
        let result = validate_output_file_colors(Some(Path::new("output.txt")), PrettyMode::All);
        assert!(result.is_err());

        // Should be OK with --pretty=format
        let result = validate_output_file_colors(Some(Path::new("output.txt")), PrettyMode::Format);
        assert!(result.is_ok());

        // Should be OK without output file
        let result = validate_output_file_colors(None, PrettyMode::All);
        assert!(result.is_ok());
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_validate_output_file_colors_unix() {
        use std::path::Path;

        // Should be OK on Unix regardless
        let result = validate_output_file_colors(Some(Path::new("output.txt")), PrettyMode::All);
        assert!(result.is_ok());
    }
}
