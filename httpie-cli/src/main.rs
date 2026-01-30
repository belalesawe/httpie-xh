use clap::Parser;
use httpie_core::client::HttpClient;
use httpie_core::request::{CompressionConfig, RequestOptions};
use httpie_output::{is_binary_content, BINARY_SUPPRESSED_NOTICE};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::Method;
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process;
use std::str::FromStr;

#[derive(Parser, Debug)]
#[command(name = "http", version, about = "HTTPie in Rust")]
struct Args {
    /// Positional arguments: [METHOD] URL [REQUEST_ITEM...]
    /// METHOD is optional and defaults to GET
    #[arg(required = true)]
    args: Vec<String>,

    /// Compress request body using deflate compression.
    /// Compression is only applied if it reduces the body size.
    /// Use twice (--compress --compress) to force compression even when the ratio is negative.
    #[arg(long = "compress", action = clap::ArgAction::Count)]
    compress: u8,

    /// Use chunked transfer encoding
    #[arg(long)]
    chunked: bool,

    /// Use multipart/form-data encoding
    #[arg(long)]
    multipart: bool,

    /// Override the response charset for decoding.
    /// By default, charset is detected from Content-Type header or auto-detected.
    #[arg(long = "response-charset")]
    response_charset: Option<String>,

    /// What to print: (H)request headers, (B)request body, (h)response headers, (b)response body
    /// Example: --print=hH prints response headers and request headers
    #[arg(short = 'p', long = "print")]
    print: Option<String>,

    /// Save output to a file instead of stdout
    #[arg(short = 'o', long = "output")]
    output: Option<PathBuf>,

    /// Verbose output: print both request and response
    #[arg(short = 'v', long = "verbose")]
    verbose: bool,

    /// Pretty-print mode: format and colorize output
    /// Options: all, colors, format, none
    #[arg(long = "pretty")]
    pretty: Option<String>,
}

fn main() {
    let args = Args::parse();

    // Parse positional arguments: [METHOD] URL [REQUEST_ITEM...]
    // If first arg looks like an HTTP method, use it; otherwise default to GET
    let (method_str, url, request_items) = if args.args.is_empty() {
        eprintln!("http: error: URL is required");
        process::exit(1);
    } else if args.args.len() == 1 {
        ("GET", args.args[0].as_str(), vec![])
    } else {
        // Check if first arg is a method
        let first_upper = args.args[0].to_uppercase();
        let known_methods = ["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS", "PATCH", "CONNECT", "TRACE"];
        if known_methods.contains(&first_upper.as_str()) {
            // First arg is method
            if args.args.len() < 2 {
                eprintln!("http: error: URL is required after method");
                process::exit(1);
            }
            (
                args.args[0].as_str(),
                args.args[1].as_str(),
                args.args[2..].to_vec(),
            )
        } else {
            // First arg is URL
            ("GET", args.args[0].as_str(), args.args[1..].to_vec())
        }
    };

    // Build request options
    let options = RequestOptions {
        compression: CompressionConfig {
            enabled: args.compress > 0,
            always: args.compress > 1,
        },
        chunked: args.chunked,
        multipart: args.multipart,
    };

    // Validate options
    if let Err(e) = options.validate() {
        eprintln!("http: error: {}", e);
        process::exit(1);
    }

    // Parse method
    let method = match method_str.to_uppercase().as_str() {
        "GET" => Method::GET,
        "POST" => Method::POST,
        "PUT" => Method::PUT,
        "DELETE" => Method::DELETE,
        "HEAD" => Method::HEAD,
        "OPTIONS" => Method::OPTIONS,
        "PATCH" => Method::PATCH,
        _ => {
            eprintln!("http: error: Unsupported HTTP method: {}", method_str);
            process::exit(1);
        }
    };

    // Parse request items to extract headers
    let mut headers = HeaderMap::new();
    for item in &request_items {
        // Check if it's a header (contains ':' but not '://')
        if item.contains(':') && !item.contains("://") {
            if let Some((key, value)) = item.split_once(':') {
                let key = key.trim();
                let value = value.trim();
                if let (Ok(header_name), Ok(header_value)) =
                    (HeaderName::from_str(key), HeaderValue::from_str(value))
                {
                    // Important: Use insert instead of append to replace any existing header
                    // This prevents duplicate Host headers
                    headers.insert(header_name, header_value);
                }
            }
        }
    }

    // Create HTTP client
    let client = match HttpClient::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("http: error: Failed to create HTTP client: {}", e);
            process::exit(2);
        }
    };

    // Build and execute request
    let request = match client.build_request(method.clone(), url, None, headers.clone(), &options)
    {
        Ok(req) => req,
        Err(e) => {
            eprintln!("http: error: {}", e);
            process::exit(1);
        }
    };

    // Determine what to print
    let print_request_headers = args.verbose || args.print.as_ref().map_or(false, |p| p.contains('H'));
    let print_request_body = args.verbose || args.print.as_ref().map_or(false, |p| p.contains('B'));
    let print_response_headers = args.verbose || args.print.as_ref().map_or(false, |p| p.contains('h'));
    let print_response_body = args.print.is_none() || args.print.as_ref().map_or(false, |p| p.contains('b'));

    // Check if stdout is a TTY (for separator formatting)
    let _stdout_isatty = atty::is(atty::Stream::Stdout);

    // Prepare output destination
    let mut output: Box<dyn Write> = if let Some(path) = &args.output {
        match File::create(path) {
            Ok(file) => Box::new(file),
            Err(e) => {
                eprintln!("http: error: Failed to open output file: {}", e);
                process::exit(1);
            }
        }
    } else {
        Box::new(io::stdout())
    };

    // Print request if needed
    if print_request_headers {
        let _ = writeln!(output, "{} {} HTTP/1.1", request.method(), request.url().path());

        // Print headers from the actual request, ensuring Host appears exactly once
        // Regression fix: https://github.com/httpie/cli/issues/235
        let mut host_printed = false;
        for (key, value) in request.headers() {
            if key.as_str().to_lowercase() == "host" {
                if !host_printed {
                    let _ = writeln!(output, "Host: {}", value.to_str().unwrap_or(""));
                    host_printed = true;
                }
                // Skip any duplicate Host headers
            } else {
                let _ = writeln!(output, "{}: {}", key, value.to_str().unwrap_or(""));
            }
        }
        let _ = writeln!(output);
    }

    if print_request_body {
        if let Some(body) = request.body() {
            if let Some(bytes) = body.as_bytes() {
                let _ = output.write_all(bytes);
                let _ = writeln!(output);
            }
        }
    }

    // Print separator between request and response
    if (print_request_headers || print_request_body) && (print_response_headers || print_response_body) {
        // When stdout is redirected (not a TTY), use a blank line separator
        // When stdout is a TTY, we could use a fancier separator
        let _ = writeln!(output);
    }

    // Execute request
    let response = match client.execute(request) {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("http: error: {}", e);
            process::exit(2);
        }
    };

    // Print response
    if print_response_headers {
        let _ = writeln!(output, "HTTP/1.1 {}", response.status());
        for (key, value) in response.headers() {
            let _ = writeln!(output, "{}: {}", key, value.to_str().unwrap_or(""));
        }
        let _ = writeln!(output);
    }

    if print_response_body {
        // Get response body as bytes to check for binary content
        match response.bytes() {
            Ok(body_bytes) => {
                // Check if content is binary
                let is_binary = is_binary_content(&body_bytes);

                // Determine if we should suppress binary output
                // Suppress if: stdout is a TTY OR pretty mode is enabled
                let stdout_is_tty = atty::is(atty::Stream::Stdout) && args.output.is_none();
                let pretty_enabled = args.pretty.as_ref().map_or(false, |p| p == "all" || p == "format");
                let should_suppress = is_binary && (stdout_is_tty || pretty_enabled);

                if should_suppress {
                    // Show binary suppression notice
                    let _ = output.write_all(BINARY_SUPPRESSED_NOTICE);
                    let _ = writeln!(output);
                } else {
                    // Output the content (binary or text)
                    let _ = output.write_all(&body_bytes);
                }
            }
            Err(e) => {
                eprintln!("http: error: Failed to read response body: {}", e);
                process::exit(2);
            }
        }
    }
}
