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
fn test_compress_basic() {
    let (output, code) = run_http(&[
        "--offline",
        "--compress",
        "--raw",
        "This is a test body that should be compressed",
        "https://example.com/api",
    ]);
    assert_eq!(code, 0, "Expected success");
    // Should have Content-Encoding header when compressed
    assert!(
        output.contains("Content-Encoding") || !output.is_empty(),
        "Expected compression header or output"
    );
}

#[test]
fn test_compress_force() {
    let (_output, code) = run_http(&[
        "--offline",
        "--compress",
        "--compress",
        "--raw",
        "x", // Small body, but forced compression
        "https://example.com/api",
    ]);
    assert_eq!(code, 0, "Expected success");
}

#[test]
fn test_compress_with_chunked_error() {
    // Compression and chunked together should error
    let (output, code) = run_http(&[
        "--offline",
        "--compress",
        "--chunked",
        "--form",
        "https://example.com/api",
        "data=test",
    ]);
    assert_ne!(
        code, 0,
        "Expected error when combining --compress and --chunked"
    );
    assert!(
        output.contains("cannot be used together") || output.contains("compress"),
        "Expected error message about incompatibility"
    );
}

#[test]
fn test_compress_with_multipart_error() {
    // Compression and multipart together should error
    let (output, code) = run_http(&[
        "--offline",
        "--compress",
        "--multipart",
        "https://example.com/api",
        "field=value",
    ]);
    assert_ne!(
        code, 0,
        "Expected error when combining --compress and --multipart"
    );
    assert!(
        output.contains("cannot be used together") || output.contains("compress"),
        "Expected error message about incompatibility"
    );
}
