use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use thiserror::Error;

/// Represents the overall Preflight configuration loaded from a file.
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub name: String, // A simple example field to ensure basic parsing
    // TODO: Add actual check configurations here (e.g., checks: Vec<CheckConfig>)
}

/// Custom error type for configuration loading and validation failures.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Configuration file not found at '{path}'")]
    FileNotFound { path: PathBuf, source: std::io::Error },
    #[error("Failed to read configuration file '{path}': {source}")]
    FileReadError { path: PathBuf, source: std::io::Error },
    #[error("Failed to parse configuration file '{path}': {source}")]
    ParseError { path: PathBuf, source: toml::de::Error },
    #[error("Invalid configuration: {0}")]
    ValidationError(String),
}

impl Config {
    /// Loads the configuration from the specified TOML file.
    /// Provides detailed error reporting for file I/O, parsing, and initial validation.
    pub fn load(path: &PathBuf) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path)
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    ConfigError::FileNotFound { path: path.clone(), source: e }
                } else {
                    ConfigError::FileReadError { path: path.clone(), source: e }
                }
            })?;

        let config: Config = toml::from_str(&content)
            .map_err(|e| ConfigError::ParseError { path: path.clone(), source: e })?;

        // Perform basic validation after successful parsing.
        config.validate()?;

        Ok(config)
    }

    /// Performs basic validation on the loaded configuration.
    /// This method will be expanded as more configuration options are added.
    fn validate(&self) -> Result<(), ConfigError> {
        // Example validation: Ensure the config has a non-empty name.
        if self.name.trim().is_empty() {
            return Err(ConfigError::ValidationError("Config 'name' cannot be empty.".to_string()));
        }
        // TODO: Add more comprehensive validation for actual checks and rules
        Ok(())
    }
}
