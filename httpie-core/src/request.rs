use crate::error::{Error, Result};
use crate::models::HttpRequest;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::collections::HashMap;
use std::io::Write;

/// Request builder for constructing HTTP requests
pub struct RequestBuilder {
    method: String,
    url: String,
    headers: HashMap<String, String>,
    body: Option<Vec<u8>>,
    files: Vec<(String, Vec<u8>)>,
    is_form: bool,
    is_multipart: bool,
    is_json: bool,
    is_chunked: bool,
    compress: u8, // 0 = no compression, 1 = auto, 2 = force
}

impl RequestBuilder {
    pub fn new(method: String, url: String) -> Self {
        Self {
            method,
            url,
            headers: HashMap::new(),
            body: None,
            files: Vec::new(),
            is_form: false,
            is_multipart: false,
            is_json: false,
            is_chunked: false,
            compress: 0,
        }
    }

    pub fn header(mut self, key: String, value: String) -> Self {
        self.headers.insert(key, value);
        self
    }

    pub fn body(mut self, body: Vec<u8>) -> Self {
        self.body = Some(body);
        self
    }

    pub fn json(mut self, is_json: bool) -> Self {
        self.is_json = is_json;
        self
    }

    pub fn form(mut self, is_form: bool) -> Self {
        self.is_form = is_form;
        self
    }

    pub fn multipart(mut self, is_multipart: bool) -> Self {
        self.is_multipart = is_multipart;
        self
    }

    pub fn chunked(mut self, is_chunked: bool) -> Self {
        self.is_chunked = is_chunked;
        self
    }

    pub fn file(mut self, name: String, content: Vec<u8>) -> Self {
        self.files.push((name, content));
        self
    }

    pub fn compress(mut self, level: u8) -> Result<Self> {
        // Validate compression with conflicting options
        if level > 0 {
            if self.is_chunked {
                return Err(Error::InvalidArgument(
                    "--compress and --chunked cannot be used together".to_string(),
                ));
            }
            if self.is_multipart {
                return Err(Error::InvalidArgument(
                    "--compress and --multipart cannot be used together".to_string(),
                ));
            }
        }
        self.compress = level;
        Ok(self)
    }

    pub fn build(mut self) -> Result<HttpRequest> {
        // Handle multipart body construction
        if self.is_multipart && (!self.files.is_empty() || self.body.is_some()) {
            self.build_multipart_body()?;
        }

        // Apply compression if requested
        if self.compress > 0 && self.body.is_some() {
            self.apply_compression()?;
        }

        // Add chunked encoding header if requested
        if self.is_chunked {
            self.headers
                .insert("Transfer-Encoding".to_string(), "chunked".to_string());
        }

        Ok(HttpRequest {
            method: self.method,
            url: self.url,
            headers: self.headers,
            body: self.body,
            is_form: self.is_form,
            is_multipart: self.is_multipart,
            is_json: self.is_json,
            is_chunked: self.is_chunked,
        })
    }

    fn build_multipart_body(&mut self) -> Result<()> {
        let boundary = "----WebKitFormBoundary7MA4YWxkTrZu0gW";
        let mut parts = Vec::new();

        // Add existing body as fields if present
        if let Some(ref body) = self.body {
            if let Ok(body_str) = String::from_utf8(body.clone()) {
                // Parse body string for key=value fields
                for field in body_str.split('&') {
                    if let Some(pos) = field.find('=') {
                        let name = &field[..pos];
                        let value = &field[pos + 1..];
                        parts.push(format!(
                            "--{}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{}",
                            boundary, name, value
                        ));
                    }
                }
            }
        }

        // Add files/fields from the files vec (which may contain both actual files and form fields)
        for (name, content) in &self.files {
            parts.push(format!(
                "--{}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{}",
                boundary,
                name,
                String::from_utf8_lossy(content)
            ));
        }

        if !parts.is_empty() {
            let multipart_body = format!("{}\r\n--{}--\r\n", parts.join("\r\n"), boundary);
            self.body = Some(multipart_body.into_bytes());
            self.headers.insert(
                "Content-Type".to_string(),
                format!("multipart/form-data; boundary={}", boundary),
            );
        }

        Ok(())
    }

    fn apply_compression(&mut self) -> Result<()> {
        if let Some(body) = &self.body {
            let original_size = body.len();

            // Compress the body
            let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
            encoder
                .write_all(body)
                .map_err(|e| Error::Compression(format!("Failed to compress body: {}", e)))?;
            let compressed = encoder
                .finish()
                .map_err(|e| Error::Compression(format!("Failed to finish compression: {}", e)))?;

            let compressed_size = compressed.len();

            // Only use compression if beneficial (or if forced with level 2)
            if self.compress >= 2 || compressed_size < original_size {
                self.body = Some(compressed);
                self.headers
                    .insert("Content-Encoding".to_string(), "deflate".to_string());
            }
        }
        Ok(())
    }
}
