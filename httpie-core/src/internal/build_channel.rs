//! Build channel detection
//!
//! This module defines the build channel (packaging method) for this installation
//! of HTTPie. This should be overridden by build systems during packaging.

/// The build channel / packaging method for this HTTPie installation
///
/// This constant represents how HTTPie was installed (e.g., "pip", "brew", "apt", etc.)
/// and is used to provide appropriate update instructions to users.
///
/// Build systems should override this value during packaging to reflect the
/// actual installation method.
pub const BUILD_CHANNEL: &str = "unknown";
