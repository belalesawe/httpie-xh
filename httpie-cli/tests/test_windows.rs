use std::process::Command;

#[cfg(target_os = "windows")]
#[test]
fn test_windows_colorized_output() {
    // Test that colorized output works on Windows terminal
    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "http",
            "--",
            "--offline",
            "https://example.com",
        ])
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    // On Windows, offline mode should still display the request
    assert!(stdout.contains("GET /"));
}

#[cfg(target_os = "windows")]
#[test]
fn test_output_file_pretty_not_allowed_on_windows() {
    // Test that --pretty=all with --output is not allowed on Windows
    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "http",
            "--",
            "--offline",
            "--pretty=all",
            "--output=test.txt",
            "https://example.com",
        ])
        .output()
        .expect("Failed to execute command");

    let stderr = String::from_utf8_lossy(&output.stderr);
    // Should error about colorized output to file on Windows
    assert!(
        stderr.contains("Colorized output to a file is not supported on Windows")
            || stderr.contains("not supported on Windows")
    );
    assert!(!output.status.success());
}

#[cfg(not(target_os = "windows"))]
#[test]
fn test_output_file_pretty_allowed_on_unix() {
    // Test that --pretty=all with --output is allowed on Unix
    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "http",
            "--",
            "--offline",
            "--pretty=all",
            "--output=/tmp/test_httpie.txt",
            "https://example.com",
        ])
        .output()
        .expect("Failed to execute command");

    // Should succeed on Unix platforms
    assert!(output.status.success());

    // Clean up
    let _ = std::fs::remove_file("/tmp/test_httpie.txt");
}
