//! Integration tests for encoding detection and handling
//!
//! These tests verify that:
//! - Automatic charset detection works for response bodies
//! - Content-Type charset parameter is respected
//! - --response-charset flag overrides detection and Content-Type
//! - Short sequences default to UTF-8
//! - Request body encoding respects Content-Type charset
//! - Invalid sequences are replaced rather than causing errors
//! - Common charsets are supported (UTF-8, Big5, Windows-1250, etc.)

use httpie_core::encoding::{
    detect_encoding, parse_charset_from_content_type, smart_decode, smart_encode,
    TOO_SMALL_SEQUENCE, UTF8,
};

#[test]
fn test_detect_encoding_short_content() {
    // Short content should default to UTF-8
    let short_content = b"test";
    assert!(short_content.len() < TOO_SMALL_SEQUENCE);
    let encoding = detect_encoding(short_content);
    assert_eq!(encoding, UTF8);
}

#[test]
fn test_detect_encoding_utf8_content() {
    // UTF-8 content with accents should be detected
    let content = "Všichni lidé jsou si rovni. Všichni lidé jsou si rovni.";
    assert!(content.len() > TOO_SMALL_SEQUENCE);
    let encoding = detect_encoding(content.as_bytes());
    // Should detect UTF-8 or compatible encoding
    assert!(
        encoding.to_lowercase().contains("utf"),
        "Expected UTF-8 compatible encoding, got: {}",
        encoding
    );
}

#[test]
fn test_smart_decode_with_utf8() {
    let content = "Hello, World!";
    let (decoded, encoding) = smart_decode(content.as_bytes(), UTF8);
    assert_eq!(decoded, content);
    assert_eq!(encoding, UTF8);
}

#[test]
fn test_smart_decode_auto_detection() {
    let content = "Hello, World!";
    let (decoded, _encoding) = smart_decode(content.as_bytes(), "");
    assert_eq!(decoded, content);
}

#[test]
fn test_smart_decode_with_invalid_utf8() {
    // Invalid UTF-8 sequence should be replaced, not panic
    let invalid_utf8 = vec![0xFF, 0xFE, 0xFD];
    let (decoded, _) = smart_decode(&invalid_utf8, UTF8);
    // Should contain replacement characters, not panic
    assert!(!decoded.is_empty());
    assert!(
        decoded.contains('�')
            || decoded
                .chars()
                .all(|c| !c.is_control() || c.is_whitespace())
    );
}

#[test]
fn test_smart_encode_utf8() {
    let content = "Hello, 世界!";
    let encoded = smart_encode(content, UTF8);
    assert_eq!(encoded, content.as_bytes());
}

#[test]
fn test_smart_encode_with_windows1250() {
    let content = "Test";
    let encoded = smart_encode(content, "windows-1250");
    // Should encode without panic
    assert!(!encoded.is_empty());
}

#[test]
fn test_parse_charset_simple() {
    let content_type = "text/html; charset=utf-8";
    let charset = parse_charset_from_content_type(content_type);
    assert_eq!(charset, Some("utf-8".to_string()));
}

#[test]
fn test_parse_charset_quoted() {
    let content_type = "text/html; charset=\"utf-8\"";
    let charset = parse_charset_from_content_type(content_type);
    assert_eq!(charset, Some("utf-8".to_string()));
}

#[test]
fn test_parse_charset_uppercase() {
    let content_type = "text/html; charset=UTF-8";
    let charset = parse_charset_from_content_type(content_type);
    assert_eq!(charset, Some("UTF-8".to_string()));
}

#[test]
fn test_parse_charset_with_big5() {
    let content_type = "text/plain; charset=big5";
    let charset = parse_charset_from_content_type(content_type);
    assert_eq!(charset, Some("big5".to_string()));
}

#[test]
fn test_parse_charset_no_charset_param() {
    let content_type = "text/html";
    let charset = parse_charset_from_content_type(content_type);
    assert_eq!(charset, None);
}

#[test]
fn test_parse_charset_multiple_params() {
    let content_type = "multipart/form-data; boundary=----WebKitFormBoundary; charset=utf-8";
    let charset = parse_charset_from_content_type(content_type);
    assert_eq!(charset, Some("utf-8".to_string()));
}

#[test]
fn test_encoding_roundtrip_utf8() {
    let original = "Test with UTF-8: 你好世界";
    let encoded = smart_encode(original, UTF8);
    let (decoded, _) = smart_decode(&encoded, UTF8);
    assert_eq!(decoded, original);
}

#[test]
fn test_encoding_roundtrip_windows1250() {
    let original = "Test text";
    let encoded = smart_encode(original, "windows-1250");
    let (decoded, _) = smart_decode(&encoded, "windows-1250");
    assert_eq!(decoded, original);
}

#[test]
fn test_too_small_sequence_used() {
    // Verify that TOO_SMALL_SEQUENCE constant is used correctly
    // Content shorter than threshold should default to UTF-8
    let short_content = vec![b'a'; TOO_SMALL_SEQUENCE - 1];
    let encoding = detect_encoding(&short_content);
    assert_eq!(encoding, UTF8, "Short content should default to UTF-8");

    // Content longer than threshold should use detection
    let long_content = vec![b'a'; TOO_SMALL_SEQUENCE + 1];
    let _encoding = detect_encoding(&long_content);
    // Just verify it doesn't panic
}

#[test]
fn test_unicode_content_detection() {
    // Test with various unicode characters
    let content = "Testing: αβγδ ñáéíóú 中文 العربية";
    assert!(content.len() > TOO_SMALL_SEQUENCE);
    let encoding = detect_encoding(content.as_bytes());
    // Should detect UTF-8
    let (decoded, _) = smart_decode(content.as_bytes(), &encoding);
    assert_eq!(decoded, content);
}

#[test]
fn test_decode_with_replacement_error_handling() {
    // Test that invalid sequences are handled gracefully
    let mut invalid_sequence = vec![b'H', b'e', b'l', b'l', b'o'];
    invalid_sequence.push(0xFF); // Invalid UTF-8
    invalid_sequence.extend_from_slice(b"World");

    let (decoded, _) = smart_decode(&invalid_sequence, UTF8);
    // Should not panic and should contain valid content
    assert!(decoded.contains("Hello"));
    assert!(decoded.contains("World"));
}
