/// Integration tests for regression fixes
/// These tests run the actual CLI binary to verify end-to-end behavior

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Helper to get the path to the http binary
fn http_bin() -> PathBuf {
    let mut path = std::env::current_exe()
        .expect("Failed to get current executable path");
    path.pop(); // Remove test binary name
    path.pop(); // Remove 'deps' directory
    path.push("http");
    path
}

/// Helper to check if httpbin.org is accessible
/// Returns true if we can connect, false otherwise
fn httpbin_accessible() -> bool {
    Command::new("curl")
        .args(&["--max-time", "5", "-s", "-o", "/dev/null", "-w", "%{http_code}", "https://httpbin.org/get"])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Test that custom Host header is not duplicated in CLI output
///
/// Regression fix for: https://github.com/httpie/cli/issues/235
#[test]
fn test_cli_host_header_overwrite() {
    if !httpbin_accessible() {
        eprintln!("Skipping test: httpbin.org not accessible");
        return;
    }

    let bin = http_bin();
    if !bin.exists() {
        eprintln!("Binary not found at {:?}, skipping test", bin);
        return;
    }

    let output = Command::new(&bin)
        .args(&[
            "--print=hH",
            "https://httpbin.org/get",
            "host:pie.dev",
        ])
        .output()
        .expect("Failed to execute http command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        eprintln!("Command failed with status: {}", output.status);
        eprintln!("Stdout: {}", stdout);
        eprintln!("Stderr: {}", stderr);
    }

    // Should succeed
    assert!(
        output.status.success(),
        "Command should succeed. Stderr: {}",
        stderr
    );

    // Count occurrences of "host:" (case-insensitive)
    let host_count = stdout.to_lowercase().matches("host:").count();

    assert_eq!(
        host_count, 1,
        "Host header should appear exactly once, found {} times in output:\n{}",
        host_count, stdout
    );

    // Verify it's the custom host we specified
    assert!(
        stdout.to_lowercase().contains("host: pie.dev"),
        "Output should contain custom Host header 'pie.dev', got:\n{}",
        stdout
    );
}

/// Test output to /dev/null
///
/// Regression fix for: https://github.com/httpie/cli/issues/252
#[test]
#[cfg(unix)]
fn test_cli_output_devnull() {
    if !httpbin_accessible() {
        eprintln!("Skipping test: httpbin.org not accessible");
        return;
    }

    let bin = http_bin();
    if !bin.exists() {
        eprintln!("Binary not found at {:?}, skipping test", bin);
        return;
    }

    let output = Command::new(&bin)
        .args(&["--output=/dev/null", "https://httpbin.org/get"])
        .output()
        .expect("Failed to execute http command");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should succeed without error
    assert!(
        output.status.success(),
        "Command should succeed when outputting to /dev/null. Stderr: {}",
        stderr
    );

    // Stdout should be empty (all output went to /dev/null)
    assert!(
        output.stdout.is_empty(),
        "Stdout should be empty when output is redirected to /dev/null"
    );
}

/// Test verbose output with redirected stdout separator
///
/// Regression fix for: https://github.com/httpie/cli/issues/1006
#[test]
fn test_cli_verbose_redirected_stdout_separator() {
    if !httpbin_accessible() {
        eprintln!("Skipping test: httpbin.org not accessible");
        return;
    }

    let bin = http_bin();
    if !bin.exists() {
        eprintln!("Binary not found at {:?}, skipping test", bin);
        return;
    }

    // Create a temporary file to simulate redirected output
    let temp_dir = std::env::temp_dir();
    let output_file = temp_dir.join("httpie_test_output.txt");

    // Clean up any existing file
    let _ = fs::remove_file(&output_file);

    let output = Command::new(&bin)
        .args(&[
            "-v",
            "--output",
            output_file.to_str().unwrap(),
            "https://httpbin.org/post",
            "a=b",
        ])
        .output()
        .expect("Failed to execute http command");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should succeed
    assert!(
        output.status.success(),
        "Command should succeed. Stderr: {}",
        stderr
    );

    // Read the output file
    let file_content = fs::read_to_string(&output_file)
        .expect("Failed to read output file");

    // Clean up
    let _ = fs::remove_file(&output_file);

    // The problematic pattern "}HTTP/" should NOT appear
    assert!(
        !file_content.contains("}HTTP/"),
        "Output should not contain '}}HTTP/' (indicates missing separator). Got:\n{}",
        file_content
    );

    // Verify proper structure
    assert!(
        file_content.contains("POST") || file_content.contains("GET"),
        "Output should contain request method"
    );
    assert!(
        file_content.contains("HTTP/"),
        "Output should contain HTTP version"
    );
}

/// Test that headers are case-insensitive for the Host header check
#[test]
fn test_cli_host_header_case_insensitive() {
    if !httpbin_accessible() {
        eprintln!("Skipping test: httpbin.org not accessible");
        return;
    }

    let bin = http_bin();
    if !bin.exists() {
        eprintln!("Binary not found at {:?}, skipping test", bin);
        return;
    }

    // Test with lowercase 'host:'
    let output = Command::new(&bin)
        .args(&[
            "--print=hH",
            "https://httpbin.org/get",
            "host:custom.example.com",
        ])
        .output()
        .expect("Failed to execute http command");

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "Command with lowercase host should succeed"
    );
    assert_eq!(
        stdout.to_lowercase().matches("host:").count(),
        1,
        "Host header should appear exactly once with lowercase 'host:'"
    );

    // Test with uppercase 'Host:'
    let output = Command::new(&bin)
        .args(&[
            "--print=hH",
            "https://httpbin.org/get",
            "Host:custom.example.com",
        ])
        .output()
        .expect("Failed to execute http command");

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "Command with uppercase Host should succeed"
    );
    assert_eq!(
        stdout.to_lowercase().matches("host:").count(),
        1,
        "Host header should appear exactly once with uppercase 'Host:'"
    );
}
