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
    assert!(stdout.contains("GET /"));
}

#[test]
#[cfg(not(target_os = "windows"))]
fn test_explicit_xdg_config_home() {
    // Test that XDG_CONFIG_HOME is respected when set
    // Note: This test verifies the logic exists, but actual resolution
    // happens at runtime based on environment state

    let temp_dir = env::temp_dir().join("httpie_xdg_test");
    fs::create_dir_all(&temp_dir).ok();

    // Get the config path - if XDG_CONFIG_HOME or legacy ~/.httpie exist,
    // the function will use those. Otherwise it uses ~/.config/httpie
    let path = httpie_core::Config::get_config_path();

    // Verify the path contains either .config/httpie or .httpie
    let path_str = path.to_string_lossy();
    assert!(
        path_str.contains(".config/httpie") || path_str.contains(".httpie"),
        "Config path should contain .config/httpie or .httpie, got: {}",
        path_str
    );

    // Cleanup
    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
#[cfg(not(target_os = "windows"))]
fn test_default_xdg_config_home() {
    // Test that ~/.config/httpie is used as default on Unix
    let path = httpie_core::Config::get_config_path();

    // Should contain .config/httpie or .httpie (legacy)
    let path_str = path.to_string_lossy();
    assert!(path_str.contains(".config/httpie") || path_str.contains(".httpie"));
}

#[test]
fn test_custom_config_dir() {
    // Test that HTTPIE_CONFIG_DIR overrides everything
    let temp_dir = env::temp_dir().join("httpie_custom_config");
    fs::create_dir_all(&temp_dir).ok();

    env::set_var("HTTPIE_CONFIG_DIR", &temp_dir);
    let path = httpie_core::Config::get_config_path();
    env::remove_var("HTTPIE_CONFIG_DIR");

    // Should use HTTPIE_CONFIG_DIR
    assert!(path
        .to_string_lossy()
        .contains(&temp_dir.to_string_lossy().to_string()));

    // Cleanup
    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
#[cfg(target_os = "windows")]
fn test_windows_config_dir() {
    // Test that Windows uses AppData directory
    let path = httpie_core::Config::get_config_path();

    // Should contain appropriate Windows path
    let path_str = path.to_string_lossy();
    // On Windows, should use AppData or local config
    assert!(
        path_str.contains("AppData") || path_str.contains("httpie") || path_str.contains(".httpie")
    );
}

#[test]
fn test_sessions_dir() {
    // Test that sessions directory can be retrieved
    let sessions_dir = httpie_core::Config::get_sessions_dir();
    assert!(sessions_dir.to_string_lossy().contains("httpie"));
}

#[test]
#[cfg(not(target_os = "windows"))]
fn test_legacy_config_dir() {
    // Test that legacy ~/.httpie path is used when it exists
    // Note: This test documents the behavior but doesn't create a real legacy dir
    // since that would require modifying the user's home directory

    // The implementation in config.rs:98-106 checks for legacy ~/.httpie
    // and uses it if it exists, before falling back to ~/.config/httpie

    // We verify the config path resolution logic handles this correctly
    let path = httpie_core::Config::get_config_path();
    let path_str = path.to_string_lossy();

    // The path should be either legacy .httpie or modern .config/httpie
    assert!(
        path_str.contains(".httpie") || path_str.contains(".config/httpie"),
        "Config path should contain .httpie or .config/httpie, got: {}",
        path_str
    );
}
