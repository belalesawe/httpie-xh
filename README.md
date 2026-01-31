# HTTPie XH - Rust Implementation

A Rust reimplementation of HTTPie, the user-friendly command-line HTTP client.

## Project Structure

This is a Cargo workspace with the following crates:

- **httpie-core**: Core HTTP functionality (request building, execution, configuration)
- **httpie-output**: Output formatting and display
- **httpie-plugins**: Plugin system (auth and extensibility)
- **httpie-cli**: Command-line interface and binaries

## Binaries

- `http`: Main HTTP client command
- `https`: HTTPS-enforcing variant of http
- `httpie`: Manager command for configuration and plugins (placeholder)

## Building

```bash
# Build all crates
cargo build --workspace

# Build release version
cargo build --workspace --release

# Run tests
cargo test --workspace
```

## Features Implemented

### Task 4: Offline Mode, Meta Features, and Default Options

#### Offline Mode (`--offline`)
Construct and display HTTP requests without sending them to the network.

```bash
# Basic offline request
./target/release/http --offline https://example.com/api

# Offline with POST and JSON data
./target/release/http --offline POST https://example.com/api foo=bar

# Offline with custom headers
./target/release/http --offline https://example.com X-Custom-Header:value
```

#### Meta Information (`--meta`)
Display request metadata including elapsed time.

```bash
./target/release/http --meta https://httpbin.org/get
```

#### Default Options from Config
Configure default command-line options in `~/.config/httpie/config.json`:

```json
{
  "default_options": ["--form"],
  "default_headers": []
}
```

#### Compression Support (`--compress`)
Compress request bodies using deflate algorithm.

```bash
# Auto-compress if beneficial
./target/release/http --compress --raw "large body" POST https://example.com/api

# Force compression
./target/release/http --compress --compress --raw "x" POST https://example.com/api
```

**Note**: Cannot combine `--compress` with `--chunked` or `--multipart`.

## Usage Examples

```bash
# Simple GET request
./target/release/http https://httpbin.org/get

# POST with JSON data
./target/release/http POST https://httpbin.org/post name=John age:=25

# Custom headers
./target/release/http https://httpbin.org/get X-Custom-Header:value

# Form data
./target/release/http --form POST https://httpbin.org/post field=value

# Offline mode (no network request)
./target/release/http --offline https://example.com/test
```

## Testing

The project includes comprehensive integration tests:

- `test_offline.rs`: Offline mode functionality
- `test_compress.rs`: Compression features
- `test_config.rs`: Configuration loading

Run tests with:
```bash
cargo test --workspace
```

## Development Status

This is an early implementation focusing on core features. Current milestone: Task 4 of Milestone 6.

### Completed Features
- ✅ Offline mode for all request types
- ✅ Meta information display (elapsed time)
- ✅ Configuration file support with default options
- ✅ Request body compression (deflate)
- ✅ Error handling for incompatible flag combinations

### Architecture

The implementation follows the specification in `PROJECT.md`:
- Modular crate structure separating concerns
- Reqwest (blocking) for HTTP with rustls for TLS
- Clap 4.x for CLI parsing
- Serde for JSON and configuration handling
- Platform-specific config paths via directories crate

## Documentation

- `FEATURES.md`: Detailed feature implementation documentation
- `PROJECT.md`: Full modernization specification

## License

BSD-3-Clause (matching original HTTPie project)
