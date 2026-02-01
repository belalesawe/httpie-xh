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

        // Build reqwest client with proxy support from environment variables
        let mut client_builder = reqwest::blocking::Client::builder();

        // Configure proxies from environment variables (HTTP_PROXY, HTTPS_PROXY, NO_PROXY)
        // reqwest automatically reads these environment variables, but we need to explicitly
        // enable this behavior
        if let Ok(http_proxy) = std::env::var("HTTP_PROXY") {
            if let Ok(proxy) = reqwest::Proxy::http(&http_proxy) {
                client_builder = client_builder.proxy(proxy);
            }
        }
        if let Ok(https_proxy) = std::env::var("HTTPS_PROXY") {
            if let Ok(proxy) = reqwest::Proxy::https(&https_proxy) {
                client_builder = client_builder.proxy(proxy);
            }
        }
        // NO_PROXY is handled automatically by reqwest

        let client = client_builder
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
        } else if request.method == "OPTIONS" {
            // For OPTIONS requests with explicit Content-Length but no body,
            // provide an empty body to prevent reqwest from removing the header
            if request
                .headers
                .keys()
                .any(|k| k.eq_ignore_ascii_case("content-length"))
            {
                req_builder = req_builder.body(vec![]);
            }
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
