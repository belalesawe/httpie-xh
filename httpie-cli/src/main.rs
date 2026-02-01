use anyhow::Result;
use httpie_cli::args::Args;
use httpie_core::internal::{check_updates, is_daemon_mode, maybe_fetch_updates, run_daemon_task};
use httpie_core::{Config, HttpClient};
use httpie_output::{validate_output_file_colors, ColorMode, OutputWriter, PrettyMode};
use std::path::Path;

fn main() {
    // Check for daemon mode first
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    if is_daemon_mode(&raw_args) {
        match run_daemon_task(&raw_args) {
            Ok(code) => std::process::exit(code),
            Err(_) => std::process::exit(1),
        }
    }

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
    let args = Args::parse_with_defaults(&config.default_options)?;

    // Parse pretty mode
    let pretty_mode = if let Some(ref pretty_str) = args.pretty {
        pretty_str
            .parse::<PrettyMode>()
            .map_err(|e| anyhow::anyhow!("Invalid pretty mode: {}", e))?
    } else {
        PrettyMode::All // Default
    };

    // Parse color mode
    let _color_mode = if args.no_color {
        ColorMode::Never
    } else if let Some(ref color_str) = args.color {
        color_str
            .parse::<ColorMode>()
            .map_err(|e| anyhow::anyhow!("Invalid color mode: {}", e))?
    } else {
        ColorMode::Auto
    };

    // Validate output file colors on Windows
    if let Some(ref output_path) = args.output {
        validate_output_file_colors(Some(Path::new(output_path)), pretty_mode)
            .map_err(|e| anyhow::anyhow!("{}", e))?;
    }

    // Check for updates and display warning if needed
    let _ = check_updates();

    // Trigger background update fetch if needed
    maybe_fetch_updates();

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

    // Create output writer with verbose mode support
    let writer = OutputWriter::new(!args.no_color).with_verbose(args.verbose);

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
