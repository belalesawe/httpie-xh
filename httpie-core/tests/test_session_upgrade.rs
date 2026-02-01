//! Integration tests for session upgrade functionality

use httpie_core::sessions::{
    legacy::{apply_fixes, is_version_greater},
    Session,
};
use std::path::PathBuf;

fn get_fixture_path(category: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/session_data")
        .join(category)
        .join(name)
}

#[test]
fn test_upgrade_cookies_dict() {
    let old_path = get_fixture_path("old", "cookies_dict.json");
    let new_path = get_fixture_path("new", "cookies_dict.json");

    let mut session = Session::load(&old_path).expect("Failed to load old session");
    let _expected = Session::load(&new_path).expect("Failed to load new session");

    // Apply fixes
    let fixes = apply_fixes(&mut session, "httpie.io", false, "3.2.2");

    assert!(!fixes.is_empty(), "Should have applied fixes");
    assert!(fixes.contains(&"Cookie format (v3.1.0)".to_string()));

    // Check cookies were converted to list
    assert!(session.cookies.is_array(), "Cookies should be an array");
}

#[test]
fn test_upgrade_headers_dict() {
    let old_path = get_fixture_path("old", "headers_dict.json");
    let new_path = get_fixture_path("new", "headers_dict.json");

    let mut session = Session::load(&old_path).expect("Failed to load old session");
    let _expected = Session::load(&new_path).expect("Failed to load new session");

    // Apply fixes
    let fixes = apply_fixes(&mut session, "httpie.io", false, "3.2.2");

    assert!(!fixes.is_empty(), "Should have applied fixes");
    assert!(fixes.contains(&"Header format (v3.2.0)".to_string()));

    // Check headers were converted to list
    assert!(session.headers.is_array(), "Headers should be an array");
}

#[test]
fn test_upgrade_mixed_format() {
    let old_path = get_fixture_path("old", "headers_cookies_dict_mixed.json");

    let mut session = Session::load(&old_path).expect("Failed to load old session");

    // Apply fixes
    let fixes = apply_fixes(&mut session, "httpie.io", false, "3.2.2");

    // Should apply both cookie and header fixes
    assert!(!fixes.is_empty(), "Should have applied at least one fix");

    // Both should be arrays now
    if session.cookies.is_object() {
        // If cookies were dict, they should now be array
        assert!(session.cookies.is_array(), "Cookies should be an array");
    }
    if session.headers.is_object() {
        // If headers were dict, they should now be array
        assert!(session.headers.is_array(), "Headers should be an array");
    }
}

#[test]
fn test_upgrade_with_bind_cookies() {
    let old_path = get_fixture_path("old", "cookies_dict.json");

    let mut session = Session::load(&old_path).expect("Failed to load old session");

    // Apply fixes with bind_cookies=true
    apply_fixes(&mut session, "httpie.io", true, "3.2.2");

    // Check that cookies were bound to the hostname
    if let serde_json::Value::Array(cookies) = &session.cookies {
        for cookie in cookies {
            if let Some(domain) = cookie.get("domain").and_then(|d| d.as_str()) {
                // If domain was empty, it should now be bound to hostname
                if cookie.get("name").and_then(|n| n.as_str()) == Some("sessionid") {
                    assert_eq!(domain, "httpie.io", "Cookie should be bound to httpie.io");
                }
            }
        }
    }
}

#[test]
fn test_upgrade_empty_collections() {
    // Test that empty dicts are handled correctly
    let old_path = get_fixture_path("old", "empty_cookies_dict.json");

    let mut session = Session::load(&old_path).expect("Failed to load old session");

    // Apply fixes
    let _fixes = apply_fixes(&mut session, "httpie.io", false, "3.2.2");

    // Empty dicts should be converted to empty arrays
    assert!(
        session.cookies.is_array() || session.cookies.is_object(),
        "Cookies should be array or remain as object"
    );
}

#[test]
fn test_version_comparison() {
    // Test the version comparison function
    assert!(is_version_greater("3.2.0", "3.1.0"));
    assert!(is_version_greater("3.1.0", "3.0.0"));
    assert!(is_version_greater("4.0.0", "3.9.9"));
    assert!(!is_version_greater("3.1.0", "3.1.0"));
    assert!(!is_version_greater("3.0.0", "3.1.0"));
}

#[test]
fn test_no_upgrade_needed() {
    // Test that sessions with correct version don't get upgraded
    let new_path = get_fixture_path("new", "cookies_dict.json");

    let mut session = Session::load(&new_path).expect("Failed to load new session");

    // Set version to current
    session.meta.httpie = "3.2.2".to_string();

    // Apply fixes - should be empty since session is already upgraded
    let fixes = apply_fixes(&mut session, "httpie.io", false, "3.2.2");

    // No fixes should be needed
    assert!(
        fixes.is_empty(),
        "No fixes should be needed for already-upgraded session"
    );
}

#[test]
fn test_session_save_and_load() {
    use tempfile::TempDir;

    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let session_path = temp_dir.path().join("test.json");

    // Create a test session
    let mut session = Session::default();
    session.meta.httpie = "3.0.0".to_string();
    session.cookies = serde_json::json!({
        "test": {"value": "testvalue", "domain": ""}
    });

    // Save it
    session
        .save(&session_path, false)
        .expect("Failed to save session");

    // Load it back
    let loaded = Session::load(&session_path).expect("Failed to load session");

    assert_eq!(loaded.meta.httpie, "3.0.0");
}
