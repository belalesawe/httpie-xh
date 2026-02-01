//! Legacy session format migration
//!
//! This module contains fixers for migrating old session formats to new ones:
//! - v3.1.0: Cookie format migration (dict → list with domain binding)
//! - v3.2.0: Header format migration (dict → list)

use super::{materialize_headers, Session};
use serde_json::Value;

/// Fix cookie format for sessions older than v3.1.0
///
/// Converts dict-style cookies to list format and optionally binds
/// domainless cookies to the specified hostname.
pub fn fix_cookie_format(session: &mut Session, hostname: &str, bind_cookies: bool) {
    // Check if cookies are in old dict format
    if let Value::Object(cookies_map) = &session.cookies {
        let mut cookies_list = Vec::new();

        for (name, cookie_data) in cookies_map {
            let mut cookie = if let Value::Object(mut obj) = cookie_data.clone() {
                obj.insert("name".to_string(), Value::String(name.clone()));
                Value::Object(obj)
            } else {
                serde_json::json!({
                    "name": name,
                    "value": cookie_data
                })
            };

            // Handle domain binding for cookies without a domain
            if let Value::Object(ref mut cookie_obj) = cookie {
                let domain = cookie_obj
                    .get("domain")
                    .and_then(|d| d.as_str())
                    .unwrap_or("");

                if domain.is_empty() {
                    if bind_cookies {
                        cookie_obj
                            .insert("domain".to_string(), Value::String(hostname.to_string()));
                    } else {
                        // Mark as explicitly None for security
                        if let Some(rest) = cookie_obj.get_mut("rest") {
                            if let Value::Object(ref mut rest_obj) = rest {
                                rest_obj.insert("is_explicit_none".to_string(), Value::Bool(true));
                            }
                        } else {
                            cookie_obj.insert(
                                "rest".to_string(),
                                serde_json::json!({
                                    "is_explicit_none": true
                                }),
                            );
                        }
                    }
                }
            }

            cookies_list.push(cookie);
        }

        session.cookies = Value::Array(cookies_list);
    }
}

/// Fix header format for sessions older than v3.2.0
///
/// Converts dict-style headers to list format.
pub fn fix_header_format(session: &mut Session) {
    // Check if headers are in old dict format
    if let Value::Object(_) = &session.headers {
        session.headers = materialize_headers(&session.headers);
    }
}

/// Apply all necessary fixes based on session version
pub fn apply_fixes(
    session: &mut Session,
    hostname: &str,
    bind_cookies: bool,
    _target_version: &str,
) -> Vec<String> {
    let mut applied_fixes = Vec::new();

    // Check session version and apply fixes
    let session_version = session.version().to_string();

    // Fix cookie format (v3.1.0)
    if is_version_greater("3.1.0", &session_version) && matches!(&session.cookies, Value::Object(_))
    {
        fix_cookie_format(session, hostname, bind_cookies);
        applied_fixes.push("Cookie format (v3.1.0)".to_string());
    }

    // Fix header format (v3.2.0)
    if is_version_greater("3.2.0", &session_version) && matches!(&session.headers, Value::Object(_))
    {
        fix_header_format(session);
        applied_fixes.push("Header format (v3.2.0)".to_string());
    }

    applied_fixes
}

/// Compare two version strings (simple semver-style comparison)
///
/// Returns true if version_1 > version_2
pub fn is_version_greater(version_1: &str, version_2: &str) -> bool {
    fn split_version(version: &str) -> Vec<u32> {
        version
            .split('.')
            .take(3)
            .filter_map(|part| part.parse::<u32>().ok())
            .collect()
    }

    let v1 = split_version(version_1);
    let v2 = split_version(version_2);

    v1 > v2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_version_greater() {
        assert!(is_version_greater("3.2.0", "3.1.0"));
        assert!(is_version_greater("3.1.0", "3.0.0"));
        assert!(is_version_greater("3.1.1", "3.1.0"));
        assert!(!is_version_greater("3.1.0", "3.1.0"));
        assert!(!is_version_greater("3.0.0", "3.1.0"));
    }

    #[test]
    fn test_fix_cookie_format() {
        let mut session = Session {
            cookies: serde_json::json!({
                "sessionid": {
                    "value": "abc123",
                    "domain": ""
                }
            }),
            ..Default::default()
        };

        fix_cookie_format(&mut session, "example.com", true);

        if let Value::Array(cookies) = &session.cookies {
            assert_eq!(cookies.len(), 1);
            let cookie = &cookies[0];
            assert_eq!(cookie["name"], "sessionid");
            assert_eq!(cookie["domain"], "example.com");
        } else {
            panic!("Cookies should be an array");
        }
    }

    #[test]
    fn test_fix_header_format() {
        let mut session = Session {
            headers: serde_json::json!({
                "User-Agent": "HTTPie/1.0",
                "Accept": "application/json"
            }),
            ..Default::default()
        };

        fix_header_format(&mut session);

        if let Value::Array(headers) = &session.headers {
            assert_eq!(headers.len(), 2);
        } else {
            panic!("Headers should be an array");
        }
    }
}
