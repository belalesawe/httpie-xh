use crate::error::Result;
use crate::request::{apply_compression, RequestOptions};
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, CONTENT_ENCODING, CONTENT_LENGTH, HOST};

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

    /// Build a request with proper handling of default headers including Host header.
    ///
    /// This method ensures that when a user provides a custom Host header, it is not
    /// duplicated or overwritten by reqwest's automatic Host header generation.
    ///
    /// Regression fix for: https://github.com/httpie/cli/issues/235
    pub fn build_request_with_default_headers(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Option<Vec<u8>>,
        headers: HeaderMap,
        options: &RequestOptions,
    ) -> Result<reqwest::blocking::Request> {
        options.validate()?;

        // Check if user provided a custom Host header
        let has_custom_host = headers.contains_key(HOST);
        let user_provided_host = headers.get(HOST).cloned();

        let mut builder = self.client.request(method.clone(), url);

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

        // Build the request first to let reqwest set its default headers
        let mut request = builder.build().map_err(crate::error::Error::Http)?;

        // Now merge in user headers, which will override any defaults
        // If user provided a Host header, it will override reqwest's default
        if let Some(custom_host) = user_provided_host {
            request.headers_mut().insert(HOST, custom_host);
        }

        // Merge other headers (skip Host if it was custom, as we already set it)
        for (name, value) in headers.iter() {
            if name != HOST || !has_custom_host {
                request.headers_mut().insert(name, value.clone());
            }
        }

        Ok(request)
    }

    /// Execute a request and return the response
    pub fn execute(
        &self,
        request: reqwest::blocking::Request,
    ) -> Result<reqwest::blocking::Response> {
        self.client
            .execute(request)
            .map_err(crate::error::Error::Http)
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
