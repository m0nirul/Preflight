use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub http_checks: Vec<HttpCheck>,
    #[serde(default)]
    pub tcp_checks: Vec<TcpCheck>,
    #[serde(default)]
    pub file_checks: Vec<FileCheck>,
    #[serde(default)]
    pub env_var_checks: Vec<EnvVarCheck>,
    #[serde(default)]
    pub command_checks: Vec<CommandCheck>,
}

#[derive(Debug, Deserialize)]
pub struct HttpCheck {
    pub name: String,
    pub url: String,
    #[serde(default = "default_http_method")]
    pub method: String,
    #[serde(default = "default_http_status")]
    pub expected_status: u16,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

fn default_http_method() -> String { "GET".to_string() }
fn default_http_status() -> u16 { 200 }

#[derive(Debug, Deserialize)]
pub struct TcpCheck {
    pub name: String,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct FileCheck {
    pub name: String,
    pub path: PathBuf,
    #[serde(default = "default_file_exists")]
    pub exists: bool,
    #[serde(default)]
    pub permissions: Option<String>, // e.g., "rwx", "r", "rw" - will need parsing
}

fn default_file_exists() -> bool { true }

#[derive(Debug, Deserialize)]
pub struct EnvVarCheck {
    pub name: String,
    pub var_name: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub pattern: Option<String>, // Regex pattern
}

#[derive(Debug, Deserialize)]
pub struct CommandCheck {
    pub name: String,
    pub command: String,
    pub args: Option<Vec<String>>,
    #[serde(default = "default_expected_exit_code")]
    pub expected_exit_code: i32,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

fn default_expected_exit_code() -> i32 { 0 }

/// Loads configuration from a YAML file.
pub fn load_config(path: &str) -> Result<Config, String> {
    let file_content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read config file '{}': {}", path, e))?;

    serde_yaml::from_str(&file_content)
        .map_err(|e| format!("Failed to parse config file '{}': {}", path, e))
}

// Example usage of config struct (for testing/future reference)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_deserialization() {
        let yaml = r#"
            http_checks:
              - name: Google Homepage
                url: https://www.google.com
                method: GET
                expected_status: 200
              - name: API Endpoint
                url: http://localhost:8080/health
                timeout_seconds: 5
            
            tcp_checks:
              - name: Database Port
                host: localhost
                port: 5432
                timeout_seconds: 2

            file_checks:
              - name: Log Directory Exists
                path: /var/log/myapp
                exists: true
              - name: Config File Readable
                path: /etc/myapp/config.yml
                exists: true
                permissions: r

            env_var_checks:
              - name: Database URL
                var_name: DATABASE_URL
                required: true
              - name: Environment Type
                var_name: APP_ENV
                required: true
                pattern: "^(dev|prod|staging)$"

            command_checks:
              - name: Docker Daemon Check
                command: docker
                args: ["info"]
                expected_exit_code: 0
              - name: Custom Script
                command: /usr/local/bin/check_service.sh
                args: ["--status"]
        #";
        let config: Config = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.http_checks.len(), 2);
        assert_eq!(config.tcp_checks.len(), 1);
        assert_eq!(config.file_checks.len(), 2);
        assert_eq!(config.env_var_checks.len(), 2);
        assert_eq!(config.command_checks.len(), 2);

        assert_eq!(config.http_checks[0].name, "Google Homepage");
        assert_eq!(config.file_checks[1].permissions, Some("r".to_string()));
        assert_eq!(config.env_var_checks[1].pattern, Some("^(dev|prod|staging)$".to_string()));
        assert_eq!(config.command_checks[0].command, "docker");
        assert_eq!(config.command_checks[0].args, Some(vec!["info".to_string()]));
    }
}
