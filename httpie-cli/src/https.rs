//! HTTPS command entry point
//!
//! This is the `https` command which is equivalent to `http` but enforces
//! HTTPS scheme when the URL doesn't specify a scheme.

use anyhow::Result;
use httpie_cli::args::Args;
use httpie_core::{Config, HttpClient};
use httpie_output::OutputWriter;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    // Load configuration
    let config = match Config::load() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Warning: Failed to load config: {}. Using defaults.", e);
            Config::default()
        }
    };

    // Parse arguments with default options from config
    let mut args = Args::parse_with_defaults(&config.default_options)?;

    // Enforce HTTPS scheme if not specified
    if !args.resolved_url.contains("://") {
        args.resolved_url = format!("https://{}", args.resolved_url);
    } else if args.resolved_url.starts_with("http://") {
        // Convert http:// to https:// for the https command
        args.resolved_url = args.resolved_url.replacen("http://", "https://", 1);
    }

    // Build the request
    let mut request_builder =
        httpie_core::request::RequestBuilder::new(args.method.clone(), args.resolved_url.clone());

    // Add headers
    for (key, value) in args.headers {
        request_builder = request_builder.header(key, value);
    }

    // Add body
    if let Some(body) = args.body {
        request_builder = request_builder.body(body);
    }

    // Add files for multipart
    for (name, content) in args.files {
        request_builder = request_builder.file(name, content);
    }

    // Set request type flags
    request_builder = request_builder.json(args.json);
    request_builder = request_builder.form(args.form);
    request_builder = request_builder.multipart(args.multipart);
    request_builder = request_builder.chunked(args.chunked);

    // Set compression
    if args.compress > 0 {
        request_builder = request_builder.compress(args.compress)?;
    }

    // Build the request
    let request = request_builder.build()?;

    // Create HTTP client
    let client = HttpClient::new().offline(args.offline).show_meta(args.meta);

    // Create output writer
    let writer = OutputWriter::new(!args.no_color);

    // In offline mode, just display the request
    if args.offline {
        let request_text = client.format_request(&request);
        writer.write_request(&request_text)?;
        return Ok(());
    }

    // Execute the request
    match client.execute(&request)? {
        Some(response) => {
            // Write response
            let headers: Vec<(String, String)> = response.headers.into_iter().collect();
            writer.write_response(response.status, &headers, &response.body)?;

            // Write metadata if requested
            if args.meta {
                if let Some(elapsed_text) = response.meta.format_elapsed() {
                    writer.write_meta(&elapsed_text)?;
                }
            }
        }
        None => {
            // Should not happen if not in offline mode
            eprintln!("Warning: No response received");
        }
    }

    Ok(())
}
