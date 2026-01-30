use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::Write;

use crate::error::{Error, Result};

/// Compress request body using deflate compression
///
/// This function compresses the request body and returns the compressed data along with
/// a boolean indicating whether compression was economical (compressed size < original size).
///
/// # Arguments
///
/// * `body` - The request body as bytes
/// * `always` - If true, compression is forced even when the ratio is negative
///
/// # Returns
///
/// Returns a tuple of (compressed_data, should_use_compressed) where:
/// - compressed_data: The deflate-compressed bytes
/// - should_use_compressed: true if compression should be used (either economical or forced)
pub fn compress_body(body: &[u8], always: bool) -> Result<(Vec<u8>, bool)> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());

    encoder
        .write_all(body)
        .map_err(|e| Error::Compression(format!("Failed to compress data: {}", e)))?;

    let compressed = encoder
        .finish()
        .map_err(|e| Error::Compression(format!("Failed to finish compression: {}", e)))?;

    let is_economical = compressed.len() < body.len();
    let should_use = is_economical || always;

    Ok((compressed, should_use))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compress_small_data_negative_ratio() {
        let data = b"foo=bar";
        let (compressed, should_use) = compress_body(data, false).unwrap();

        // Small data typically doesn't compress well
        assert!(
            !should_use,
            "Small data should not be compressed by default"
        );
        assert!(compressed.len() > data.len());
    }

    #[test]
    fn test_compress_small_data_forced() {
        let data = b"foo=bar";
        let (compressed, should_use) = compress_body(data, true).unwrap();

        // With always=true, compression is forced
        assert!(should_use, "Compression should be forced with always=true");
        assert!(!compressed.is_empty());
    }

    #[test]
    fn test_compress_large_data() {
        // Create a large repeating pattern that compresses well
        let data = "a".repeat(1000);
        let (compressed, should_use) = compress_body(data.as_bytes(), false).unwrap();

        // Large repeating data should compress well
        assert!(
            should_use,
            "Large repeating data should compress economically"
        );
        assert!(compressed.len() < data.len());
    }

    #[test]
    fn test_decompress_roundtrip() {
        use flate2::read::DeflateDecoder;
        use std::io::Read;

        let original = b"Hello, World! This is a test message.";
        let (compressed, _) = compress_body(original, true).unwrap();

        // Decompress and verify
        let mut decoder = DeflateDecoder::new(&compressed[..]);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed).unwrap();

        assert_eq!(original, decompressed.as_slice());
    }
}
