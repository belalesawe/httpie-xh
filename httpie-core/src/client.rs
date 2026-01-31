use crate::error::{Error, Result};
use crate::models::{HttpRequest, HttpResponse, RequestMeta};
use std::time::Instant;

/// HTTP client for executing requests
pub struct HttpClient {
    offline: bool,
    show_meta: bool,
}

impl HttpClient {
    pub fn new() -> Self {
        Self {
            offline: false,
            show_meta: false,
        }
    }

    pub fn offline(mut self, offline: bool) -> Self {
        self.offline = offline;
        self
    }

    pub fn show_meta(mut self, show_meta: bool) -> Self {
        self.show_meta = show_meta;
        self
    }

    /// Execute a request (or simulate it in offline mode)
    pub fn execute(&self, request: &HttpRequest) -> Result<Option<HttpResponse>> {
        if self.offline {
            // In offline mode, we don't actually send the request
            // Just return None to indicate no response
            return Ok(None);
        }

        let start = Instant::now();

        // Build reqwest client
        let client = reqwest::blocking::Client::builder()
            .build()
            .map_err(|e| Error::Network(format!("Failed to create client: {}", e)))?;

        // Build request
        let mut req_builder = match request.method.as_str() {
            "GET" => client.get(&request.url),
            "POST" => client.post(&request.url),
            "PUT" => client.put(&request.url),
            "DELETE" => client.delete(&request.url),
            "HEAD" => client.head(&request.url),
            "PATCH" => client.patch(&request.url),
            method => client.request(
                reqwest::Method::from_bytes(method.as_bytes())
                    .map_err(|e| Error::RequestBuild(format!("Invalid method: {}", e)))?,
                &request.url,
            ),
        };

        // Add headers
        for (key, value) in &request.headers {
            req_builder = req_builder.header(key, value);
        }

        // Add body
        if let Some(body) = &request.body {
            req_builder = req_builder.body(body.clone());
        }

        // Send request
        let response = req_builder
            .send()
            .map_err(|e| Error::Network(format!("Failed to send request: {}", e)))?;

        let elapsed = start.elapsed();

        // Extract response data
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body = response
            .bytes()
            .map_err(|e| Error::Network(format!("Failed to read response body: {}", e)))?
            .to_vec();

        let mut meta = RequestMeta::new();
        if self.show_meta {
            meta = meta.with_elapsed(elapsed);
        }

        Ok(Some(HttpResponse {
            status,
            headers,
            body,
            meta,
        }))
    }

    /// Format a request for display (used in offline mode and debugging)
    pub fn format_request(&self, request: &HttpRequest) -> String {
        request.format_for_display()
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}
