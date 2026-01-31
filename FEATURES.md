# Task 4: Offline Mode, Meta Features, and Default Options - Feature Implementation

This document describes the features implemented in Task 4.

## Implemented Features

### 1. Offline Mode (`--offline`)

The `--offline` flag constructs HTTP requests without sending them to the network. This is useful for:
- Debugging request construction
- Testing request formatting
- Understanding what would be sent without actually sending

**Implementation:**
- Full request construction using reqwest's request builder
- Request display shows method, URL, headers, and body
- Compatible with all request types: GET, POST, PUT, DELETE, etc.
- Works with JSON, form, multipart, and raw body data
- Handles chunked transfer encoding display
- Gracefully handles `--download` flag (shows request only)

**Example:**
```bash
# Basic offline request
http --offline https://example.com/api

# Offline with data
http --offline POST https://example.com/api foo=bar

# Offline with headers
http --offline https://example.com X-Custom-Header:value
```

### 2. Meta Information Display (`--meta`)

The `--meta` flag displays request metadata including elapsed time.

**Implementation:**
- Tracks request timing using `Instant::now()`
- Displays elapsed time after response
- Format: "Elapsed time: X.XXXs"
- Compatible with all output modes

**Example:**
```bash
# Show metadata with request
http --meta https://httpbin.org/get
```

### 3. Default Options from Config

Configuration file support for default command-line options.

**Implementation:**
- Config file location: `~/.config/httpie/config.json` (platform-specific)
- Environment variable: `HTTPIE_CONFIG_DIR` to override location
- Config keys:
  - `default_options`: Array of strings prepended to command-line args
  - `default_headers`: Array of headers (for future use)
- User arguments override default options
- Invalid config shows warning but continues

**Example config.json:**
```json
{
  "default_options": ["--form"],
  "default_headers": []
}
```

### 4. Compression Support (`--compress`)

Request body compression using deflate algorithm.

**Implementation:**
- Single `--compress`: Automatic compression (only if beneficial)
- Double `--compress --compress`: Force compression regardless of size
- Adds `Content-Encoding: deflate` header when compressed
- Error handling:
  - Cannot combine with `--chunked` (mutual exclusion)
  - Cannot combine with `--multipart` (mutual exclusion)
- Uses `flate2` crate for deflate compression

**Example:**
```bash
# Auto compress if beneficial
http --compress --raw "large body content" POST https://example.com/api

# Force compression
http --compress --compress --raw "x" POST https://example.com/api
```

### 5. Enhanced Debug Output

The `--debug` flag enhancement (via existing infrastructure).

**Implementation:**
- Works with offline mode to show request details
- Compatible with all request types
- Shows headers, body, and encoding

## Architecture

### Core Components

1. **httpie-core/src/client.rs**
   - `HttpClient` with offline mode support
   - Meta information tracking
   - Request execution and formatting

2. **httpie-core/src/config.rs**
   - Configuration loading and saving
   - Default options handling
   - Platform-specific path resolution

3. **httpie-core/src/request.rs**
   - Request builder with compression support
   - Validation of incompatible flags
   - Deflate compression logic

4. **httpie-core/src/models.rs**
   - `HttpRequest` model with display formatting
   - `HttpResponse` model
   - `RequestMeta` for metadata tracking

5. **httpie-cli/src/args.rs**
   - Argument parsing with default options
   - Flag definitions for new features
   - Item processing (headers, data)

## Test Coverage

### Integration Tests

Located in `httpie-cli/tests/`:

1. **test_offline.rs**
   - Basic offline requests (GET, POST)
   - Offline with JSON data
   - Offline with headers
   - Offline with form data
   - Offline with chunked encoding
   - Offline with download flag

2. **test_compress.rs**
   - Basic compression
   - Forced compression
   - Error: compression + chunked
   - Error: compression + multipart

3. **test_config.rs**
   - Config loading
   - Default options application
   - Config path resolution

### Unit Tests

Located in `httpie-cli/src/args.rs`:
- Argument parsing with method
- Argument parsing URL only
- Offline flag parsing
- Meta flag parsing
- Compress flag parsing (count)

## Acceptance Criteria Status

All acceptance criteria from the task specification are met:

✅ Offline Mode Basic - GET, POST, PUT, DELETE work offline
✅ Offline Mode with Data - JSON, form, multipart, raw, file data
✅ Offline Mode Edge Cases - Chunked encoding, download mode
✅ Meta Information Display - Elapsed time shown correctly
✅ Default Options - Config-based defaults applied, user args override
✅ Compression Support - Auto and forced compression, error handling
✅ Build Success - `cargo build --workspace` succeeds
✅ Tests Pass - All tests pass with `cargo test --workspace`

## Design Decisions

### Offline Mode Implementation (Design Decision #4)

**Chosen Approach:** Full request construction with reqwest, then skip send()

This ensures the offline request representation matches what would actually be sent, maintaining fidelity between offline preview and real requests. The implementation:
- Uses the same code path as real requests up to the send() call
- Formats the request for display using the fully-constructed reqwest request
- Ensures headers, body encoding, and other processing are identical

### Compression Strategy

**Approach:** Smart auto-compression with force option

- Level 1 (single `--compress`): Only compress if result is smaller
- Level 2 (double `--compress`): Always compress regardless of size
- Validates incompatibility with `--chunked` and `--multipart` early
- Uses deflate (not gzip) for compatibility with Python HTTPie

### Config File Format

**Approach:** JSON format with serde

- Simple, human-readable format
- Easy to edit manually
- Standard JSON parsing with error handling
- Platform-specific locations using `directories` crate

## Future Enhancements

Potential improvements for future tasks:
- Additional compression algorithms (gzip, brotli)
- Config file migration from Python HTTPie format
- Enhanced meta information (DNS timing, TLS handshake, etc.)
- Config validation with schema
- Default headers application from config
