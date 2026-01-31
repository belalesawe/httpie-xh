use std::process::Command;

fn run_http(args: &[&str]) -> (String, i32) {
    let output = Command::new("cargo")
        .arg("run")
        .arg("--bin")
        .arg("http")
        .arg("--")
        .args(args)
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let combined = format!("{}{}", stdout, stderr);

    (combined, output.status.code().unwrap_or(1))
}

#[test]
fn test_offline_basic() {
    let (output, code) = run_http(&["--offline", "https://this-should.never-resolve/foo"]);
    assert_eq!(code, 0, "Expected success, got: {}", output);
    assert!(
        output.contains("GET /foo"),
        "Expected 'GET /foo' in output: {}",
        output
    );
}

#[test]
fn test_offline_post() {
    let (output, code) = run_http(&["--offline", "POST", "https://example.com/api"]);
    assert_eq!(code, 0, "Expected success");
    assert!(
        output.contains("POST /api"),
        "Expected 'POST /api' in output: {}",
        output
    );
}

#[test]
fn test_offline_with_json_data() {
    let (output, code) = run_http(&["--offline", "https://example.com/api", "foo=bar"]);
    assert_eq!(code, 0, "Expected success");
    assert!(
        output.contains("POST /api"),
        "Expected POST method for data"
    );
    // Should contain JSON body
    assert!(
        output.contains("foo") && output.contains("bar"),
        "Expected foo=bar in body"
    );
}

#[test]
fn test_offline_with_header() {
    let (output, code) = run_http(&[
        "--offline",
        "https://example.com/api",
        "X-Custom-Header:test-value",
    ]);
    assert_eq!(code, 0, "Expected success");
    assert!(
        output.contains("X-Custom-Header: test-value"),
        "Expected custom header in output"
    );
}

#[test]
fn test_offline_form() {
    let (output, code) = run_http(&[
        "--offline",
        "--form",
        "https://example.com/form",
        "field1=value1",
    ]);
    assert_eq!(code, 0, "Expected success");
    assert!(output.contains("POST /form"), "Expected POST for form data");
    assert!(
        output.contains("field1=value1"),
        "Expected form data in body"
    );
}

#[test]
fn test_offline_chunked() {
    let (output, code) = run_http(&[
        "--offline",
        "--chunked",
        "--form",
        "https://example.com/upload",
        "data=test",
    ]);
    assert_eq!(code, 0, "Expected success");
    assert!(
        output.contains("Transfer-Encoding: chunked"),
        "Expected chunked encoding header"
    );
}

#[test]
fn test_offline_download() {
    // In offline mode with --download, should still work (just show request)
    let (output, code) = run_http(&["--offline", "--download", "https://example.com/file.zip"]);
    assert_eq!(code, 0, "Expected success");
    assert!(output.contains("GET /file.zip"), "Expected GET request");
}

#[test]
fn test_offline_raw() {
    let (output, code) = run_http(&[
        "--offline",
        "--raw",
        "foo bar",
        "https://example.com/foo",
    ]);
    assert_eq!(code, 0, "Expected success");
    assert!(output.contains("POST /foo"), "Expected POST with raw body");
    assert!(output.contains("foo bar"), "Expected raw body content");
}

#[test]
fn test_offline_multipart() {
    let (output, code) = run_http(&[
        "--offline",
        "--multipart",
        "https://example.com/foo",
        "foo=bar",
    ]);
    assert_eq!(code, 0, "Expected success");
    assert!(output.contains("POST /foo"), "Expected POST for multipart");
    assert!(
        output.contains("name=\"foo\""),
        "Expected multipart field format: {}",
        output
    );
}

#[test]
fn test_offline_from_file() {
    use std::fs;
    use std::io::Write;

    // Create a temporary file
    let temp_file = "/tmp/test_httpie_file.txt";
    let mut file = fs::File::create(temp_file).expect("Failed to create temp file");
    file.write_all(b"test file content")
        .expect("Failed to write to temp file");

    let (output, code) = run_http(&["--offline", "https://example.com/foo", &format!("@{}", temp_file)]);
    assert_eq!(code, 0, "Expected success");
    assert!(output.contains("POST /foo"), "Expected POST with file");
    assert!(
        output.contains("test file content"),
        "Expected file content in body"
    );

    // Clean up
    fs::remove_file(temp_file).ok();
}
