// Integration tests for MCP command functionality
use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_mcp_list_no_servers() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("No MCP servers configured"));
}

#[test]
fn test_mcp_list_json_empty() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("list")
        .arg("--json")
        .assert()
        .success()
        .stdout(predicate::str::contains("[]"));
}

#[test]
fn test_mcp_get_nonexistent_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    // Create a config.toml with no servers
    fs::create_dir_all(codex_home).unwrap();
    fs::write(codex_home.join("config.toml"), "[mcp]\n").unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("get")
        .arg("nonexistent")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No MCP server named 'nonexistent' found"));
}

#[test]
fn test_mcp_remove_nonexistent_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();
    fs::write(codex_home.join("config.toml"), "[mcp]\n").unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("remove")
        .arg("nonexistent")
        .assert()
        .success()
        .stdout(predicate::str::contains("No MCP server named 'nonexistent' found"));
}

#[test]
fn test_mcp_add_stdio_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .success()
        .stdout(predicate::str::contains("Added global MCP server 'test-server'"));

    // Verify the server was added to config
    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(config_content.contains("test-server"));
    assert!(config_content.contains("node"));
}

#[test]
fn test_mcp_add_stdio_server_with_args() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .arg("--port")
        .arg("3000")
        .assert()
        .success();

    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(config_content.contains("test-server"));
    assert!(config_content.contains("--port"));
    assert!(config_content.contains("3000"));
}

#[test]
fn test_mcp_add_stdio_server_with_env() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--env")
        .arg("API_KEY=secret123")
        .arg("--env")
        .arg("DEBUG=true")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .success();

    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(config_content.contains("API_KEY"));
    assert!(config_content.contains("DEBUG"));
}

#[test]
fn test_mcp_add_http_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("http-server")
        .arg("--url")
        .arg("https://example.com/mcp")
        .assert()
        .success()
        .stdout(predicate::str::contains("Added global MCP server 'http-server'"));

    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(config_content.contains("http-server"));
    assert!(config_content.contains("https://example.com/mcp"));
}

#[test]
fn test_mcp_add_http_server_with_bearer_token() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("http-server")
        .arg("--url")
        .arg("https://example.com/mcp")
        .arg("--bearer-token-env-var")
        .arg("MCP_TOKEN")
        .assert()
        .success();

    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(config_content.contains("MCP_TOKEN"));
}

#[test]
fn test_mcp_add_invalid_server_name() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Server name with invalid characters
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("invalid@server!")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid server name"));
}

#[test]
fn test_mcp_add_empty_server_name() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .failure();
}

#[test]
fn test_mcp_add_without_transport() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Neither --command nor --url provided
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_mcp_remove_existing_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // First add a server
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .success();

    // Then remove it
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("remove")
        .arg("test-server")
        .assert()
        .success()
        .stdout(predicate::str::contains("Removed global MCP server 'test-server'"));

    // Verify it's gone
    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(!config_content.contains("test-server"));
}

#[test]
fn test_mcp_list_after_adding_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Add a server
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .success();

    // List should show it
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("test-server"))
        .stdout(predicate::str::contains("node"));
}

#[test]
fn test_mcp_get_existing_server() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Add a server
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .arg("--port")
        .arg("3000")
        .assert()
        .success();

    // Get should show details
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("get")
        .arg("test-server")
        .assert()
        .success()
        .stdout(predicate::str::contains("test-server"))
        .stdout(predicate::str::contains("node"))
        .stdout(predicate::str::contains("3000"));
}

#[test]
fn test_mcp_get_json_format() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Add a server
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .success();

    // Get with --json
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("get")
        .arg("test-server")
        .arg("--json")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\":"))
        .stdout(predicate::str::contains("\"test-server\""))
        .stdout(predicate::str::contains("\"transport\""));
}

#[test]
fn test_mcp_add_with_valid_server_names() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Test various valid server names
    let valid_names = vec![
        "simple",
        "with-dash",
        "with_underscore",
        "with123numbers",
        "UPPERCASE",
        "MixedCase",
        "name-with-multiple-dashes",
        "name_with_multiple_underscores",
    ];

    for name in valid_names {
        Command::cargo_bin("codex")
            .unwrap()
            .env("CODEX_HOME", codex_home)
            .arg("mcp")
            .arg("add")
            .arg(name)
            .arg("--")
            .arg("node")
            .arg("server.js")
            .assert()
            .success()
            .stdout(predicate::str::contains(format!("Added global MCP server '{}'", name)));
    }
}

#[test]
fn test_mcp_add_with_invalid_server_names() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Test various invalid server names
    let invalid_names = vec![
        "with space",
        "with@symbol",
        "with!exclamation",
        "with.dot",
        "with/slash",
        "with\\backslash",
    ];

    for name in invalid_names {
        Command::cargo_bin("codex")
            .unwrap()
            .env("CODEX_HOME", codex_home)
            .arg("mcp")
            .arg("add")
            .arg(name)
            .arg("--")
            .arg("node")
            .arg("server.js")
            .assert()
            .failure()
            .stderr(predicate::str::contains("invalid server name"));
    }
}

#[test]
fn test_mcp_multiple_servers() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Add multiple servers
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("server1")
        .arg("--")
        .arg("node")
        .arg("server1.js")
        .assert()
        .success();

    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("server2")
        .arg("--")
        .arg("python")
        .arg("server2.py")
        .assert()
        .success();

    // List should show both
    let mut cmd = Command::cargo_bin("codex").unwrap();
    cmd.env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("server1"))
        .stdout(predicate::str::contains("server2"));
}

#[test]
fn test_mcp_env_var_parsing() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Test valid env var formats
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--env")
        .arg("KEY=value")
        .arg("--env")
        .arg("ANOTHER_KEY=another value with spaces")
        .arg("--env")
        .arg("EMPTY=")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .success();

    let config_content = fs::read_to_string(codex_home.join("config.toml")).unwrap();
    assert!(config_content.contains("KEY"));
    assert!(config_content.contains("ANOTHER_KEY"));
    assert!(config_content.contains("EMPTY"));
}

#[test]
fn test_mcp_env_var_invalid_format() {
    let temp_dir = TempDir::new().unwrap();
    let codex_home = temp_dir.path();

    fs::create_dir_all(codex_home).unwrap();

    // Missing '=' separator
    Command::cargo_bin("codex")
        .unwrap()
        .env("CODEX_HOME", codex_home)
        .arg("mcp")
        .arg("add")
        .arg("test-server")
        .arg("--env")
        .arg("INVALID_ENV_VAR")
        .arg("--")
        .arg("node")
        .arg("server.js")
        .assert()
        .failure()
        .stderr(predicate::str::contains("KEY=VALUE"));
}
