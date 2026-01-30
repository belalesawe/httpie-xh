//! Character encoding detection and conversion
//!
//! This module provides functions for:
//! - Automatic charset detection from response bodies
//! - Decoding content using detected or specified encoding
//! - Encoding content with error replacement
//!
//! The implementation uses `encoding_rs` for encoding/decoding and `chardetng`
//! for automatic charset detection, mimicking the behavior of the Python implementation.

use encoding_rs::{Encoding, UTF_8};

/// UTF-8 encoding name constant
pub const UTF8: &str = "utf-8";

/// Minimum content length for reliable charset detection
/// Content shorter than this will default to UTF-8
pub const TOO_SMALL_SEQUENCE: usize = 32;

/// Detect the character encoding of the given content
///
/// For content longer than TOO_SMALL_SEQUENCE, this function attempts automatic
/// detection using chardetng. For shorter content, it defaults to UTF-8 to avoid
/// unreliable detection results.
///
/// # Arguments
///
/// * `content` - The byte content to detect encoding for
///
/// # Returns
///
/// The detected encoding name as a string
pub fn detect_encoding(content: &[u8]) -> String {
    if content.len() <= TOO_SMALL_SEQUENCE {
        return UTF8.to_string();
    }

    // Use chardetng for automatic detection
    let mut detector = chardetng::EncodingDetector::new();
    detector.feed(content, true);
    let encoding = detector.guess(None, true);

    encoding.name().to_lowercase()
}

/// Decode content using the specified encoding
///
/// If no encoding is provided (empty string), this function will attempt to detect
/// the encoding automatically. Unicode errors are replaced with the replacement character.
///
/// # Arguments
///
/// * `content` - The byte content to decode
/// * `encoding` - The encoding name (empty string for auto-detection)
///
/// # Returns
///
/// A tuple of (decoded_string, actual_encoding_used)
pub fn smart_decode(content: &[u8], encoding: &str) -> (String, String) {
    let encoding_name = if encoding.is_empty() {
        detect_encoding(content)
    } else {
        encoding.to_string()
    };

    let enc = Encoding::for_label(encoding_name.as_bytes()).unwrap_or(UTF_8);

    let (decoded, _, _) = enc.decode(content);
    (decoded.into_owned(), enc.name().to_lowercase())
}

/// Encode content using the specified encoding
///
/// Unicode errors are replaced with the replacement character.
///
/// # Arguments
///
/// * `content` - The string content to encode
/// * `encoding` - The encoding name
///
/// # Returns
///
/// The encoded bytes
pub fn smart_encode(content: &str, encoding: &str) -> Vec<u8> {
    let enc = Encoding::for_label(encoding.as_bytes()).unwrap_or(UTF_8);

    let (encoded, _, _) = enc.encode(content);
    encoded.into_owned()
}

/// Parse charset from Content-Type header
///
/// Extracts the charset parameter from a Content-Type header value.
///
/// # Arguments
///
/// * `content_type` - The Content-Type header value
///
/// # Returns
///
/// The charset name if found, None otherwise
pub fn parse_charset_from_content_type(content_type: &str) -> Option<String> {
    // Parse the content type looking for charset parameter
    for part in content_type.split(';') {
        let part = part.trim();
        // Handle both "charset=value" and "charset = value"
        if let Some(eq_pos) = part.find('=') {
            let key = part[..eq_pos].trim().to_lowercase();
            if key == "charset" {
                let charset = part[eq_pos + 1..]
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'');
                if !charset.is_empty() {
                    return Some(charset.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_encoding_short_sequence() {
        let content = b"]\"foo\"";
        assert_eq!(detect_encoding(content), UTF8);
    }

    #[test]
    fn test_detect_encoding_utf8() {
        let content = "Všichni lidé jsou si rovni. Všichni lidé jsou si rovni.".as_bytes();
        let detected = detect_encoding(content);
        // Should detect UTF-8 or compatible
        assert!(detected == UTF8 || detected == "utf-8" || detected.contains("utf"));
    }

    #[test]
    fn test_smart_decode_utf8() {
        let content = "Hello, World!".as_bytes();
        let (decoded, encoding) = smart_decode(content, UTF8);
        assert_eq!(decoded, "Hello, World!");
        assert_eq!(encoding, UTF8);
    }

    #[test]
    fn test_smart_decode_auto_detect() {
        let content = "Hello, World!".as_bytes();
        let (decoded, _encoding) = smart_decode(content, "");
        assert_eq!(decoded, "Hello, World!");
    }

    #[test]
    fn test_smart_encode_utf8() {
        let content = "Hello, World!";
        let encoded = smart_encode(content, UTF8);
        assert_eq!(encoded, content.as_bytes());
    }

    #[test]
    fn test_smart_decode_with_replacement() {
        // Invalid UTF-8 sequence
        let content = vec![0xFF, 0xFE, 0xFD];
        let (decoded, _) = smart_decode(&content, UTF8);
        // Should not panic, should use replacement character
        assert!(!decoded.is_empty());
    }

    #[test]
    fn test_parse_charset_from_content_type_simple() {
        assert_eq!(
            parse_charset_from_content_type("text/html; charset=utf-8"),
            Some("utf-8".to_string())
        );
    }

    #[test]
    fn test_parse_charset_from_content_type_quoted() {
        assert_eq!(
            parse_charset_from_content_type("text/html; charset=\"utf-8\""),
            Some("utf-8".to_string())
        );
    }

    #[test]
    fn test_parse_charset_from_content_type_uppercase() {
        assert_eq!(
            parse_charset_from_content_type("text/html; charset=UTF-8"),
            Some("UTF-8".to_string())
        );
    }

    #[test]
    fn test_parse_charset_from_content_type_no_charset() {
        assert_eq!(parse_charset_from_content_type("text/html"), None);
    }

    #[test]
    fn test_parse_charset_from_content_type_multiple_params() {
        assert_eq!(
            parse_charset_from_content_type("text/html; boundary=something; charset=big5"),
            Some("big5".to_string())
        );
    }
}
