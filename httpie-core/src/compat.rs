//! Platform compatibility module
//!
//! This module provides platform detection and compatibility flags,
//! similar to httpie/compat.py in the Python implementation.

/// Check if the current platform is Windows
pub const IS_WINDOWS: bool = cfg!(target_os = "windows");

/// Check if the binary is a frozen/packaged executable
///
/// This is always false for Rust binaries (there's no equivalent to Python's
/// sys.frozen), but we keep the constant for API compatibility.
pub const IS_FROZEN: bool = false;

/// Runtime platform detection
pub fn is_windows() -> bool {
    IS_WINDOWS
}

/// Check if running in a frozen/packaged environment
pub fn is_frozen() -> bool {
    IS_FROZEN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_constants() {
        // Test that constants are accessible
        let _ = IS_WINDOWS;
        let _ = IS_FROZEN;
    }

    #[test]
    fn test_platform_functions() {
        // Test that functions work
        assert_eq!(is_windows(), IS_WINDOWS);
        assert_eq!(is_frozen(), IS_FROZEN);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_windows_detection() {
        // On Windows, these should be true
        assert!(is_windows());
        assert_eq!(is_windows(), IS_WINDOWS);
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn test_non_windows_detection() {
        // On non-Windows, these should be false
        assert!(!is_windows());
        assert_eq!(is_windows(), IS_WINDOWS);
    }
}
