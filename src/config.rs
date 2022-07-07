use serde::Deserialize;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Config {
    // Placeholder fields for now, will be expanded later
    pub name: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug)]
pub enum ConfigError {
    NotFound(String),
    ReadError(String, io::Error),
    ParseError(String, serde_yaml::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::NotFound(path) => write!(f, "Configuration file not found at: {}", path),
            ConfigError::ReadError(path, err) => write!(f, "Failed to read configuration file '{}': {}", path, err),
            ConfigError::ParseError(path, err) => write!(f, "Failed to parse configuration file '{}': {}", path, err),
        }
    }
}

impl std::error::Error for ConfigError {}

pub fn load_config<P: AsRef<Path>>(path: P) -> Result<Config, ConfigError> {
    let path_str = path.as_ref().to_string_lossy().into_owned();

    let contents = fs::read_to_string(&path)
        .map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                ConfigError::NotFound(path_str.clone())
            } else {
                ConfigError::ReadError(path_str.clone(), e)
            }
        })?;

    serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError(path_str.clone(), e))
}
