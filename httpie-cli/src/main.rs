use clap::Parser;
use httpie_core::client::HttpClient;
use httpie_core::request::{CompressionConfig, RequestOptions};
use reqwest::header::HeaderMap;
use reqwest::Method;
use std::process;

#[derive(Parser, Debug)]
#[command(name = "http", version, about = "HTTPie in Rust")]
struct Args {
    /// URL to request
    url: String,

    /// HTTP method (GET, POST, PUT, DELETE, etc.)
    #[arg(default_value = "GET")]
    method: String,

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
}

fn main() {
    let args = Args::parse();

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

    // Create HTTP client
    let client = match HttpClient::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("http: error: Failed to create HTTP client: {}", e);
            process::exit(2);
        }
    };

    // Parse method
    let method = match args.method.to_uppercase().as_str() {
        "GET" => Method::GET,
        "POST" => Method::POST,
        "PUT" => Method::PUT,
        "DELETE" => Method::DELETE,
        "HEAD" => Method::HEAD,
        "OPTIONS" => Method::OPTIONS,
        "PATCH" => Method::PATCH,
        _ => {
            eprintln!("http: error: Unsupported HTTP method: {}", args.method);
            process::exit(1);
        }
    };

    // For now, just build the request to demonstrate the compression feature
    // In a full implementation, we would execute it and display the response
    match client.build_request(method, &args.url, None, HeaderMap::new(), &options) {
        Ok(_req) => {
            println!(
                "Request built successfully with compression: {}",
                options.compression.enabled
            );
            if options.compression.always {
                println!("Compression forced (always mode)");
            }
        }
        Err(e) => {
            eprintln!("http: error: {}", e);
            process::exit(1);
        }
    }
}
