/// Binary response handling for terminal safety
///
/// This module provides detection and suppression of binary content
/// to prevent terminal corruption when displaying binary data.

/// Notice shown when binary data is suppressed
pub const BINARY_SUPPRESSED_NOTICE: &[u8] = b"\n\
+-----------------------------------------+\n\
| NOTE: binary data not shown in terminal |\n\
+-----------------------------------------+";

/// Checks if content appears to be binary
///
/// Returns true if the content contains null bytes, which is a strong
/// indicator of binary data.
pub fn is_binary_content(data: &[u8]) -> bool {
    data.contains(&0)
}

/// Checks if a content type indicates binary data
///
/// Returns true if the content type is not a text type.
pub fn is_binary_content_type(content_type: Option<&str>) -> bool {
    match content_type {
        None => false,
        Some(ct) => {
            let ct_lower = ct.to_lowercase();
            // Text types that should not be considered binary
            if ct_lower.starts_with("text/")
                || ct_lower.contains("json")
                || ct_lower.contains("xml")
                || ct_lower.contains("html")
                || ct_lower.contains("javascript")
                || ct_lower.contains("ecmascript")
            {
                false
            } else {
                // Other types are potentially binary
                !ct_lower.starts_with("text/")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_content_detection_with_null_bytes() {
        let binary_data = b"hello\0world";
        assert!(is_binary_content(binary_data));
    }

    #[test]
    fn test_binary_content_detection_without_null_bytes() {
        let text_data = b"hello world";
        assert!(!is_binary_content(text_data));
    }

    #[test]
    fn test_binary_content_type_text() {
        assert!(!is_binary_content_type(Some("text/plain")));
        assert!(!is_binary_content_type(Some("text/html")));
        assert!(!is_binary_content_type(Some("text/xml")));
    }

    #[test]
    fn test_binary_content_type_json() {
        assert!(!is_binary_content_type(Some("application/json")));
        assert!(!is_binary_content_type(Some("application/vnd.api+json")));
    }

    #[test]
    fn test_binary_content_type_binary() {
        assert!(is_binary_content_type(Some("image/png")));
        assert!(is_binary_content_type(Some("application/octet-stream")));
        assert!(is_binary_content_type(Some("application/pdf")));
    }

    #[test]
    fn test_binary_content_type_none() {
        assert!(!is_binary_content_type(None));
    }
}
