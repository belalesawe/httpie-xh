//! Integration tests for request compression
//!
//! These tests verify that:
//! - --compress flag compresses request bodies
//! - Compression is skipped when ratio is negative (unless forced)
//! - Double --compress forces compression
//! - Content-Encoding header is set correctly
//! - --compress cannot be combined with --chunked or --multipart

use httpie_core::request::{CompressionConfig, RequestOptions};

#[test]
fn test_cannot_combine_compress_with_chunked() {
    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: false,
        },
        chunked: true,
        multipart: false,
    };

    let result = opts.validate();
    assert!(
        result.is_err(),
        "Should fail when combining --compress and --chunked"
    );

    let err_msg = result.unwrap_err().to_string();
    assert!(
        err_msg.contains("cannot combine --compress and --chunked"),
        "Error message should mention incompatibility: {}",
        err_msg
    );
}

#[test]
fn test_cannot_combine_compress_with_multipart() {
    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: false,
        },
        chunked: false,
        multipart: true,
    };

    let result = opts.validate();
    assert!(
        result.is_err(),
        "Should fail when combining --compress and --multipart"
    );

    let err_msg = result.unwrap_err().to_string();
    assert!(
        err_msg.contains("cannot combine --compress and --multipart"),
        "Error message should mention incompatibility: {}",
        err_msg
    );
}

#[test]
fn test_compress_skip_negative_ratio() {
    use httpie_core::request::apply_compression;

    // Small data that doesn't compress well
    let body = b"foo=bar".to_vec();

    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: false, // Don't force compression
        },
        chunked: false,
        multipart: false,
    };

    let mut builder = reqwest::blocking::Client::new().post("http://example.com");
    let (result, was_compressed) =
        apply_compression(&mut builder, Some(body.clone()), &opts).unwrap();

    // Should return original body (not compressed) when ratio is negative
    assert_eq!(
        result,
        Some(body),
        "Should skip compression for negative ratio"
    );
    assert!(!was_compressed, "Compression should not have been applied");
}

#[test]
fn test_compress_force_with_negative_ratio() {
    use httpie_core::request::apply_compression;

    // Small data that doesn't compress well
    let body = b"foo=bar".to_vec();

    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: true, // Force compression
        },
        chunked: false,
        multipart: false,
    };

    let mut builder = reqwest::blocking::Client::new().post("http://example.com");
    let (result, was_compressed) =
        apply_compression(&mut builder, Some(body.clone()), &opts).unwrap();

    // Should return compressed body (different from original)
    assert!(result.is_some());
    let compressed = result.unwrap();
    assert_ne!(compressed, body, "Should use compressed body when forced");
    assert!(
        was_compressed,
        "Compression should have been applied when forced"
    );
}

#[test]
fn test_compress_large_data() {
    use httpie_core::compression::compress_body;

    // Large repeating data that compresses well
    let body = "a".repeat(1000);
    let (compressed, should_use) = compress_body(body.as_bytes(), false).unwrap();

    assert!(should_use, "Should compress large repeating data");
    assert!(
        compressed.len() < body.len(),
        "Compressed size should be smaller"
    );
}

#[test]
fn test_compression_roundtrip() {
    use flate2::read::DeflateDecoder;
    use httpie_core::compression::compress_body;
    use std::io::Read;

    let original = b"Hello, World! This is a test message that should compress well because it has repeating patterns and is somewhat long.";
    let (compressed, should_use) = compress_body(original, true).unwrap();

    assert!(should_use, "Compression should be used");

    // Decompress and verify
    let mut decoder = DeflateDecoder::new(&compressed[..]);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();

    assert_eq!(
        original,
        decompressed.as_slice(),
        "Decompressed data should match original"
    );
}

#[test]
fn test_content_encoding_header_with_compressible_data() {
    use httpie_core::client::HttpClient;
    use httpie_core::request::{CompressionConfig, RequestOptions};
    use reqwest::header::HeaderMap;

    let client = HttpClient::new().unwrap();

    // Large repeating data that compresses well
    let large_body = "a".repeat(1000).into_bytes();
    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: false,
        },
        chunked: false,
        multipart: false,
    };

    let req = client
        .build_request(
            reqwest::Method::POST,
            "http://example.com",
            Some(large_body),
            HeaderMap::new(),
            &opts,
        )
        .unwrap();

    // Should have Content-Encoding header set to "deflate"
    assert!(
        req.headers().contains_key("content-encoding"),
        "Content-Encoding header should be present for compressible data"
    );
    assert_eq!(
        req.headers().get("content-encoding").unwrap(),
        "deflate",
        "Content-Encoding should be set to deflate"
    );
}

#[test]
fn test_content_encoding_header_skipped_for_negative_ratio() {
    use httpie_core::client::HttpClient;
    use httpie_core::request::{CompressionConfig, RequestOptions};
    use reqwest::header::HeaderMap;

    let client = HttpClient::new().unwrap();

    // Small data that doesn't compress well
    let small_body = b"foo=bar".to_vec();
    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: false,
        },
        chunked: false,
        multipart: false,
    };

    let req = client
        .build_request(
            reqwest::Method::POST,
            "http://example.com",
            Some(small_body),
            HeaderMap::new(),
            &opts,
        )
        .unwrap();

    // Should NOT have Content-Encoding header
    assert!(
        !req.headers().contains_key("content-encoding"),
        "Content-Encoding header should NOT be present when compression is skipped"
    );
}

#[test]
fn test_content_encoding_header_forced() {
    use httpie_core::client::HttpClient;
    use httpie_core::request::{CompressionConfig, RequestOptions};
    use reqwest::header::HeaderMap;

    let client = HttpClient::new().unwrap();

    // Small data that doesn't compress well, but force compression
    let small_body = b"foo=bar".to_vec();
    let opts = RequestOptions {
        compression: CompressionConfig {
            enabled: true,
            always: true, // Force compression
        },
        chunked: false,
        multipart: false,
    };

    let req = client
        .build_request(
            reqwest::Method::POST,
            "http://example.com",
            Some(small_body),
            HeaderMap::new(),
            &opts,
        )
        .unwrap();

    // SHOULD have Content-Encoding header even with negative ratio
    assert!(
        req.headers().contains_key("content-encoding"),
        "Content-Encoding header should be present when compression is forced"
    );
    assert_eq!(
        req.headers().get("content-encoding").unwrap(),
        "deflate",
        "Content-Encoding should be set to deflate"
    );
}
