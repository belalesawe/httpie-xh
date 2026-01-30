use crate::error::Result;
use crate::request::{apply_compression, RequestOptions};
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, CONTENT_ENCODING, CONTENT_LENGTH};

/// HTTP client wrapper
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    /// Create a new HTTP client
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .build()
            .map_err(crate::error::Error::Http)?;

        Ok(Self { client })
    }

    /// Build a request with the given options
    pub fn build_request(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Option<Vec<u8>>,
        headers: HeaderMap,
        options: &RequestOptions,
    ) -> Result<reqwest::blocking::Request> {
        options.validate()?;

        let mut builder = self.client.request(method, url).headers(headers);

        // Apply compression if needed
        let (final_body, was_compressed) = apply_compression(&mut builder, body, options)?;

        if let Some(body_bytes) = final_body {
            if was_compressed {
                builder = builder
                    .header(CONTENT_ENCODING, "deflate")
                    .header(CONTENT_LENGTH, body_bytes.len())
                    .body(body_bytes);
            } else {
                builder = builder.body(body_bytes);
            }
        }

        builder.build().map_err(crate::error::Error::Http)
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new().expect("Failed to create default HTTP client")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = HttpClient::new();
        assert!(client.is_ok());
    }

    #[test]
    fn test_build_request_without_compression() {
        let client = HttpClient::new().unwrap();
        let options = RequestOptions::default();

        let result = client.build_request(
            reqwest::Method::GET,
            "http://example.com",
            None,
            HeaderMap::new(),
            &options,
        );

        assert!(result.is_ok());
    }
}
