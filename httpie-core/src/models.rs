use std::collections::HashMap;
use std::time::Duration;

/// Represents an HTTP request to be executed or displayed
#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
    pub is_form: bool,
    pub is_multipart: bool,
    pub is_json: bool,
    pub is_chunked: bool,
}

impl HttpRequest {
    pub fn new(method: String, url: String) -> Self {
        Self {
            method,
            url,
            headers: HashMap::new(),
            body: None,
            is_form: false,
            is_multipart: false,
            is_json: false,
            is_chunked: false,
        }
    }

    pub fn with_header(mut self, key: String, value: String) -> Self {
        self.headers.insert(key, value);
        self
    }

    pub fn with_body(mut self, body: Vec<u8>) -> Self {
        self.body = Some(body);
        self
    }

    pub fn format_for_display(&self) -> String {
        let mut output = String::new();

        // Request line
        let (path, host_header) = match url::Url::parse(&self.url) {
            Ok(url) => {
                let path = if url.query().is_some() {
                    format!("{}?{}", url.path(), url.query().unwrap())
                } else {
                    url.path().to_string()
                };
                let host = url.host_str().map(|h| {
                    if let Some(port) = url.port() {
                        format!("{}:{}", h, port)
                    } else {
                        h.to_string()
                    }
                });
                (path, host)
            }
            Err(_) => {
                // If URL parsing fails, use the URL as-is
                (self.url.clone(), None)
            }
        };

        output.push_str(&format!("{} {} HTTP/1.1\n", self.method, path));

        // Check if user provided a custom Host header
        let has_custom_host = self.headers.keys().any(|k| k.eq_ignore_ascii_case("host"));

        // Host header - only add auto-generated one if user didn't provide custom one
        if !has_custom_host {
            if let Some(host) = host_header {
                output.push_str(&format!("Host: {}\n", host));
            }
        }

        // Other headers (including custom Host header if provided)
        for (key, value) in &self.headers {
            output.push_str(&format!("{}: {}\n", key, value));
        }

        // Body
        if let Some(body) = &self.body {
            output.push('\n');
            if let Ok(body_str) = String::from_utf8(body.clone()) {
                output.push_str(&body_str);
            } else {
                output.push_str("<binary data>");
            }
        }

        output
    }
}

/// Represents an HTTP response
#[derive(Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub meta: RequestMeta,
}

/// Metadata about the request/response
#[derive(Debug, Clone, Default)]
pub struct RequestMeta {
    pub elapsed_time: Option<Duration>,
}

impl RequestMeta {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_elapsed(mut self, duration: Duration) -> Self {
        self.elapsed_time = Some(duration);
        self
    }

    pub fn format_elapsed(&self) -> Option<String> {
        self.elapsed_time.map(|d| {
            let secs = d.as_secs_f64();
            format!("Elapsed time: {:.3}s", secs)
        })
    }
}
