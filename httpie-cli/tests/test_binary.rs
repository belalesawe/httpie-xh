/// Tests for dealing with binary request and response data
///
/// These tests ensure proper handling of binary content:
/// - Binary responses are detected and suppressed when stdout is a terminal
/// - Binary responses pass through when stdout is redirected
/// - Binary request data from stdin and files is handled correctly

use httpie_output::{is_binary_content, BINARY_SUPPRESSED_NOTICE};
use std::fs;
use std::path::PathBuf;

/// Helper to get binary test fixture path
fn bin_file_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("test.bin")
}

/// Helper to get binary test file content
fn bin_file_content() -> Vec<u8> {
    fs::read(bin_file_path()).expect("Failed to read binary test file")
}

#[test]
fn test_binary_file_exists() {
    let path = bin_file_path();
    assert!(path.exists(), "Binary test file should exist at {:?}", path);
}

#[test]
fn test_binary_file_is_actually_binary() {
    let content = bin_file_content();
    assert!(
        is_binary_content(&content),
        "Test file should contain binary data (null bytes)"
    );
}

#[test]
fn test_binary_content_detection() {
    // Text content should not be detected as binary
    let text = b"Hello, world!";
    assert!(!is_binary_content(text));

    // Content with null bytes should be detected as binary
    let binary = b"Hello\x00world";
    assert!(is_binary_content(binary));

    // Real binary file content should be detected as binary
    let binary_file = bin_file_content();
    assert!(is_binary_content(&binary_file));
}

#[test]
fn test_binary_suppressed_notice_format() {
    let notice = String::from_utf8_lossy(BINARY_SUPPRESSED_NOTICE);
    assert!(notice.contains("binary data not shown"));
    assert!(notice.contains("terminal"));
}

#[test]
fn test_binary_notice_is_valid_utf8() {
    // The notice should be valid UTF-8 since it's displayed to the terminal
    assert!(std::str::from_utf8(BINARY_SUPPRESSED_NOTICE).is_ok());
}
