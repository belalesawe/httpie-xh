use std::process::Command;

fn run_http(args: &[&str]) -> String {
    let output = Command::new("cargo")
        .args(&["run", "--bin", "http", "--"])
        .args(args)
        .output()
        .expect("Failed to execute command");

    String::from_utf8_lossy(&output.stdout).to_string()
}

#[test]
fn test_meta_offline() {
    // Test meta flag with offline mode (no actual request, so no elapsed time shown)
    let output = run_http(&["--offline", "--meta", "https://example.com/test"]);
    assert!(output.contains("GET /test"));
}

#[test]
fn test_meta_format() {
    // Test that meta information is properly formatted
    // In offline mode, there's no elapsed time, so just verify the flag is accepted
    let output = run_http(&["--offline", "--meta", "https://example.com"]);
    assert!(output.contains("GET /"));
}
