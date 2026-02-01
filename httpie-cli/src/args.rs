use anyhow::{anyhow, Result};
use clap::Parser;
use std::collections::HashMap;

/// HTTPie-like HTTP client
#[derive(Parser, Debug)]
#[command(name = "http")]
#[command(about = "HTTPie-like HTTP client in Rust", long_about = None)]
#[command(version)]
pub struct Args {
    /// HTTP method (GET, POST, PUT, DELETE, etc.) or URL
    /// If only one positional argument is provided, it's treated as the URL
    /// and GET is used as the default method.
    #[arg(required = true)]
    pub method_or_url: String,

    /// URL to request (if method is provided first)
    pub url: Option<String>,

    /// Request headers and data (Header:Value, key=value, key:=json)
    #[arg(trailing_var_arg = true)]
    pub items: Vec<String>,

    // Resolved fields (not from CLI directly)
    #[arg(skip)]
    pub method: String,

    #[arg(skip)]
    pub resolved_url: String,

    /// Offline mode - construct request without sending
    #[arg(long)]
    pub offline: bool,

    /// Show request metadata (elapsed time, etc.)
    #[arg(long)]
    pub meta: bool,

    /// Compress request body (use twice to force)
    #[arg(long, action = clap::ArgAction::Count)]
    pub compress: u8,

    /// Use JSON for request body
    #[arg(long, short = 'j')]
    pub json: bool,

    /// Use form encoding for request body
    #[arg(long, short = 'f')]
    pub form: bool,

    /// Use multipart form encoding
    #[arg(long)]
    pub multipart: bool,

    /// Use chunked transfer encoding
    #[arg(long)]
    pub chunked: bool,

    /// Raw request body (read from stdin or argument)
    #[arg(long)]
    pub raw: bool,

    /// Disable colors
    #[arg(long)]
    pub no_color: bool,

    /// Pretty print mode: none, all, colors, format (default: auto)
    #[arg(long)]
    pub pretty: Option<String>,

    /// Output file path
    #[arg(long, short = 'o')]
    pub output: Option<String>,

    /// Download mode (placeholder for compatibility)
    #[arg(long, short = 'd')]
    pub download: bool,

    /// Debug mode - show extra information
    #[arg(long)]
    pub debug: bool,

    /// Verbose mode - show request and response with separators
    #[arg(long, short = 'v')]
    pub verbose: bool,

    /// Color mode: auto, always, never (default: auto)
    #[arg(long)]
    pub color: Option<String>,

    // Parsed data (not directly from CLI)
    #[arg(skip)]
    pub headers: HashMap<String, String>,

    #[arg(skip)]
    pub body: Option<Vec<u8>>,

    #[arg(skip)]
    pub files: Vec<(String, Vec<u8>)>,
}

impl Args {
    /// Parse arguments with default options prepended
    pub fn parse_with_defaults(default_options: &[String]) -> Result<Self> {
        let mut all_args: Vec<String> = std::env::args().collect();

        // If we have default options, insert them after the program name
        if !default_options.is_empty() {
            let mut new_args = vec![all_args[0].clone()];
            new_args.extend(default_options.iter().cloned());
            if all_args.len() > 1 {
                new_args.extend(all_args.drain(1..));
            }
            all_args = new_args;
        }

        // Parse with clap - let clap handle --help and --version by exiting
        let mut args = match Args::try_parse_from(&all_args) {
            Ok(args) => args,
            Err(e) => {
                // Handle help and version normally (they exit with code 0)
                if e.kind() == clap::error::ErrorKind::DisplayHelp
                    || e.kind() == clap::error::ErrorKind::DisplayVersion
                {
                    e.exit();
                }
                return Err(anyhow!("{}", e));
            }
        };

        // Resolve method and URL
        args.resolve_method_and_url()?;

        // Post-process items into headers and body
        args.process_items()?;

        // Validate platform-specific constraints
        args.validate_platform_constraints()?;

        Ok(args)
    }

    /// Validate platform-specific constraints
    fn validate_platform_constraints(&self) -> Result<()> {
        // On Windows, colorized output to files is not supported
        #[cfg(target_os = "windows")]
        {
            if self.output.is_some() {
                if let Some(pretty) = &self.pretty {
                    if pretty == "all" {
                        return Err(anyhow!(
                            "Colorized output to a file is not supported on Windows. \
                             Use --pretty=format to disable colors when using --output."
                        ));
                    }
                }
            }
        }

        Ok(())
    }

    /// Resolve the method and URL from positional arguments
    fn resolve_method_and_url(&mut self) -> Result<()> {
        // Check if the first positional argument is an HTTP method or URL
        let http_methods = [
            "GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS", "TRACE", "CONNECT",
        ];

        // Special handling for --raw mode
        if self.raw {
            // In raw mode: [METHOD] RAW_BODY URL
            // or: RAW_BODY URL (default to POST)
            if http_methods.contains(&self.method_or_url.to_uppercase().as_str()) {
                // First arg is a method
                self.method = self.method_or_url.to_uppercase();
                if let Some(url) = &self.url {
                    // Second arg is raw body, need to find URL in items
                    if !self.items.is_empty() {
                        self.resolved_url = self.items[0].clone();
                        self.items = self.items[1..].to_vec();
                        // Store raw body in url field temporarily
                        self.items.insert(0, url.clone());
                    } else {
                        return Err(anyhow!("URL is required for --raw mode"));
                    }
                } else {
                    return Err(anyhow!(
                        "Raw body and URL are required when specifying a method"
                    ));
                }
            } else {
                // First arg is raw body, second is URL
                if let Some(url) = &self.url {
                    self.method = "POST".to_string(); // Default to POST for --raw
                    self.resolved_url = url.clone();
                    // method_or_url is the raw body, store it in items for processing
                    self.items.insert(0, self.method_or_url.clone());
                } else {
                    return Err(anyhow!("URL is required for --raw mode"));
                }
            }
            return Ok(());
        }

        if http_methods.contains(&self.method_or_url.to_uppercase().as_str()) {
            // First arg is a method
            self.method = self.method_or_url.to_uppercase();
            if let Some(url) = &self.url {
                self.resolved_url = url.clone();
            } else {
                return Err(anyhow!("URL is required when specifying a method"));
            }
        } else {
            // First arg is a URL, use GET as default
            self.method = "GET".to_string();
            self.resolved_url = self.method_or_url.clone();
            // If url field is set, treat it as the first item
            if let Some(url) = &self.url {
                // This was actually a data item, not a URL
                self.items.insert(0, url.clone());
            }
        }

        Ok(())
    }

    /// Process request items (headers, data, etc.)
    fn process_items(&mut self) -> Result<()> {
        use std::fs;
        use std::io::Read;

        let mut body_parts: Vec<String> = Vec::new();
        let mut json_parts: Vec<(String, serde_json::Value)> = Vec::new();
        let mut is_json_body = false;
        let mut raw_body_content: Option<String> = None;

        // If raw mode, first item should be the raw body
        if self.raw && !self.items.is_empty() {
            raw_body_content = Some(self.items[0].clone());
            // Remove the raw body from items
            self.items = self.items[1..].to_vec();
        }

        for item in &self.items {
            if let Some(file_path) = item.strip_prefix('@') {
                // File upload (@file or @/path/to/file)
                let content = if file_path.is_empty() {
                    // @ alone means read from stdin
                    let mut buffer = String::new();
                    std::io::stdin().read_to_string(&mut buffer)?;
                    buffer.into_bytes()
                } else {
                    fs::read(file_path)
                        .map_err(|e| anyhow!("Failed to read file '{}': {}", file_path, e))?
                };

                if self.multipart {
                    // For multipart, track as a file
                    self.files.push((file_path.to_string(), content));
                } else {
                    // For non-multipart, use as body
                    self.body = Some(content);
                }

                // Force POST if method is GET
                if self.method == "GET" {
                    self.method = "POST".to_string();
                }
            } else if item.contains(":=") {
                // Raw JSON value (key:=json)
                let parts: Vec<&str> = item.splitn(2, ":=").collect();
                if parts.len() == 2 {
                    let key = parts[0].trim();
                    let json_value: serde_json::Value = serde_json::from_str(parts[1].trim())
                        .map_err(|e| anyhow!("Invalid JSON value for '{}': {}", key, e))?;
                    json_parts.push((key.to_string(), json_value));
                    is_json_body = true;
                }
            } else if item.contains(':') && !item.contains("://") {
                // Header (Key:Value)
                let parts: Vec<&str> = item.splitn(2, ':').collect();
                if parts.len() == 2 {
                    let key = parts[0].trim();
                    let value = parts[1].trim();
                    self.headers.insert(key.to_string(), value.to_string());
                }
            } else if item.contains('=') {
                // Data field (key=value)
                if self.multipart {
                    let parts: Vec<&str> = item.splitn(2, '=').collect();
                    if parts.len() == 2 {
                        // Store as a "file" with empty filename to trigger multipart handling
                        self.files
                            .push((parts[0].to_string(), parts[1].as_bytes().to_vec()));
                    }
                } else {
                    body_parts.push(item.clone());
                    if !self.form {
                        is_json_body = true;
                    }
                }
            }
        }

        // Handle raw body if provided
        if let Some(raw_content) = raw_body_content {
            self.body = Some(raw_content.into_bytes());
            // Force POST if method is GET
            if self.method == "GET" {
                self.method = "POST".to_string();
            }
        } else if !json_parts.is_empty() || (!body_parts.is_empty() && is_json_body) {
            // Construct JSON body
            self.json = true;
            let mut json_obj = serde_json::Map::new();

            // Add simple key=value pairs as strings
            for part in body_parts {
                let kv: Vec<&str> = part.splitn(2, '=').collect();
                if kv.len() == 2 {
                    json_obj.insert(
                        kv[0].to_string(),
                        serde_json::Value::String(kv[1].to_string()),
                    );
                }
            }

            // Add raw JSON values
            for (key, value) in json_parts {
                json_obj.insert(key, value);
            }

            self.body = Some(serde_json::to_string(&json_obj)?.into_bytes());

            // Force POST if method is GET and we have a body
            if self.method == "GET" {
                self.method = "POST".to_string();
            }
        } else if !body_parts.is_empty() {
            // Form body
            self.body = Some(body_parts.join("&").into_bytes());

            // Force POST if method is GET and we have a body
            if self.method == "GET" {
                self.method = "POST".to_string();
            }
        }

        // Force POST if multipart mode has files/data
        if self.multipart && !self.files.is_empty() && self.method == "GET" {
            self.method = "POST".to_string();
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_with_method() {
        let args = vec!["http", "GET", "https://example.com"];
        let mut parsed = Args::try_parse_from(args).unwrap();
        parsed.resolve_method_and_url().unwrap();
        assert_eq!(parsed.method, "GET");
        assert_eq!(parsed.resolved_url, "https://example.com");
    }

    #[test]
    fn test_parse_url_only() {
        let args = vec!["http", "https://example.com"];
        let mut parsed = Args::try_parse_from(args).unwrap();
        parsed.resolve_method_and_url().unwrap();
        assert_eq!(parsed.method, "GET");
        assert_eq!(parsed.resolved_url, "https://example.com");
    }

    #[test]
    fn test_parse_offline() {
        let args = vec!["http", "--offline", "https://example.com"];
        let parsed = Args::try_parse_from(args).unwrap();
        assert!(parsed.offline);
    }

    #[test]
    fn test_parse_meta() {
        let args = vec!["http", "--meta", "https://example.com"];
        let parsed = Args::try_parse_from(args).unwrap();
        assert!(parsed.meta);
    }

    #[test]
    fn test_parse_compress() {
        let args = vec!["http", "--compress", "--compress", "https://example.com"];
        let parsed = Args::try_parse_from(args).unwrap();
        assert_eq!(parsed.compress, 2);
    }
}
