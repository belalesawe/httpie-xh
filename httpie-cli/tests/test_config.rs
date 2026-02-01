use std::env;
use std::fs;
use std::process::Command;

#[test]
fn test_config_loading() {
    // Test that config can be created and loaded
    let config = httpie_core::Config::default();
    assert_eq!(config.default_options.len(), 0);
}

#[test]
fn test_config_with_default_options() {
    // Create a temporary config
    let temp_dir = env::temp_dir();
    let config_path = temp_dir.join("httpie_test_config.json");

    // Write config with default options
    let config_content = r#"{
        "default_options": ["--form"],
        "default_headers": []
    }"#;

    fs::write(&config_path, config_content).expect("Failed to write config");

    // Load and verify
    let config = httpie_core::Config::load_from(&config_path).expect("Failed to load config");
    assert_eq!(config.default_options, vec!["--form"]);

    // Cleanup
    let _ = fs::remove_file(&config_path);
}

#[test]
fn test_config_path_resolution() {
    // Just verify that we can get a config path
    let path = httpie_core::Config::get_config_path();
    assert!(
        path.to_string_lossy().contains("httpie") || path.to_string_lossy().contains(".httpie")
    );
}

#[test]
fn test_config_warning_on_invalid() {
    // Create a temporary invalid config
    let temp_dir = env::temp_dir();
    let config_path = temp_dir.join("httpie_invalid_config.json");

    // Write invalid JSON
    fs::write(&config_path, "{ invalid json }").expect("Failed to write config");

    // Load should fail gracefully
    let config = httpie_core::Config::load_from(&config_path);
    assert!(config.is_err());

    // Cleanup
    let _ = fs::remove_file(&config_path);
}

#[test]
fn test_default_options_integration() {
    // Test that default options work with actual CLI
    let output = Command::new("cargo")
        .args(&["run", "--bin", "http", "--", "--offline", "https://example.com"])
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("GET /"));
}
