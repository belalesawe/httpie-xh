use crate::compression;
use crate::error::{Error, Result};

/// Configuration for request compression
#[derive(Debug, Clone, Default)]
pub struct CompressionConfig {
    /// Enable compression
    pub enabled: bool,
    /// Force compression even when ratio is negative
    pub always: bool,
}

/// Request builder options
#[derive(Debug, Clone, Default)]
pub struct RequestOptions {
    /// Compression configuration
    pub compression: CompressionConfig,
    /// Use chunked transfer encoding
    pub chunked: bool,
    /// Use multipart encoding
    pub multipart: bool,
}

impl RequestOptions {
    /// Validate that the options are compatible
    pub fn validate(&self) -> Result<()> {
        if self.compression.enabled && self.chunked {
            return Err(Error::InvalidArgument(
                "cannot combine --compress and --chunked".to_string(),
            ));
        }

        if self.compression.enabled && self.multipart {
            return Err(Error::InvalidArgument(
                "cannot combine --compress and --multipart".to_string(),
            ));
        }

        Ok(())
    }
}

/// Apply compression to a request if configured
///
/// This function compresses the body if enabled and beneficial.
/// It will:
/// 1. Extract the request body
/// 2. Compress it using deflate
/// 3. Compare sizes and decide whether to use compression
/// 4. Return the body (compressed or not) and a flag indicating if compression was applied
///
/// Returns: (Option<body_bytes>, was_compressed)
pub fn apply_compression(
    _request: &mut reqwest::blocking::RequestBuilder,
    body: Option<Vec<u8>>,
    options: &RequestOptions,
) -> Result<(Option<Vec<u8>>, bool)> {
    if !options.compression.enabled {
        return Ok((body, false));
    }

    options.validate()?;

    let Some(body_bytes) = body else {
        return Ok((None, false));
    };

    if body_bytes.is_empty() {
        return Ok((Some(body_bytes), false));
    }

    let (compressed, should_use) =
        compression::compress_body(&body_bytes, options.compression.always)?;

    if should_use {
        tracing::debug!(
            "Compressing request body: {} bytes -> {} bytes",
            body_bytes.len(),
            compressed.len()
        );
        Ok((Some(compressed), true))
    } else {
        tracing::debug!(
            "Skipping compression (negative ratio): {} bytes -> {} bytes",
            body_bytes.len(),
            compressed.len()
        );
        Ok((Some(body_bytes), false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_compress_and_chunked() {
        let opts = RequestOptions {
            compression: CompressionConfig {
                enabled: true,
                always: false,
            },
            chunked: true,
            multipart: false,
        };

        let result = opts.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("cannot combine --compress and --chunked"));
    }

    #[test]
    fn test_validate_compress_and_multipart() {
        let opts = RequestOptions {
            compression: CompressionConfig {
                enabled: true,
                always: false,
            },
            chunked: false,
            multipart: true,
        };

        let result = opts.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("cannot combine --compress and --multipart"));
    }

    #[test]
    fn test_validate_valid_options() {
        let opts = RequestOptions {
            compression: CompressionConfig {
                enabled: true,
                always: false,
            },
            chunked: false,
            multipart: false,
        };

        assert!(opts.validate().is_ok());
    }
}
