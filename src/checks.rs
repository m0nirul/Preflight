use crate::config::{Config, HttpCheck, TcpCheck, FileCheck, EnvVarCheck, CommandCheck};
use std::io::ErrorKind;
use std::process::Command;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

/// Trait for any check that can be executed.
pub trait ExecutableCheck {
    fn name(&self) -> &str;
    async fn execute(&self) -> Result<(), String>;
}

pub async fn run_all_checks(config: &Config) -> Result<(), Vec<String>> {
    let mut failures = Vec::new();

    println!("--- Running Preflight Checks ---");

    for check in &config.http_checks {
        match check.execute().await {
            Ok(_) => println!("[OK] HTTP Check: {}", check.name()),
            Err(e) => {
                eprintln!("[FAIL] HTTP Check: {} - {}", check.name(), e);
                failures.push(format!("HTTP Check '{}' failed: {}", check.name(), e));
            }
        }
    }

    for check in &config.tcp_checks {
        match check.execute().await {
            Ok(_) => println!("[OK] TCP Check: {}", check.name()),
            Err(e) => {
                eprintln!("[FAIL] TCP Check: {} - {}", check.name(), e);
                failures.push(format!("TCP Check '{}' failed: {}", check.name(), e));
            }
        }
    }

    for check in &config.file_checks {
        match check.execute().await { // File checks don't strictly need async, but implementing trait uniformity
            Ok(_) => println!("[OK] File Check: {}", check.name()),
            Err(e) => {
                eprintln!("[FAIL] File Check: {} - {}", check.name(), e);
                failures.push(format!("File Check '{}' failed: {}", check.name(), e));
            }
        }
    }

    for check in &config.env_var_checks {
        match check.execute().await { // Env checks don't strictly need async, but implementing trait uniformity
            Ok(_) => println!("[OK] Env Var Check: {}", check.name()),
            Err(e) => {
                eprintln!("[FAIL] Env Var Check: {} - {}", check.name(), e);
                failures.push(format!("Env Var Check '{}' failed: {}", check.name(), e));
            }
        }
    }

    for check in &config.command_checks {
        match check.execute().await {
            Ok(_) => println!("[OK] Command Check: {}", check.name()),
            Err(e) => {
                eprintln!("[FAIL] Command Check: {} - {}", check.name(), e);
                failures.push(format!("Command Check '{}' failed: {}", check.name(), e));
            }
        }
    }

    println!("--- Preflight Checks Complete ---");

    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}


// --- Implementations for specific check types ---

impl ExecutableCheck for HttpCheck {
    fn name(&self) -> &str {
        &self.name
    }

    async fn execute(&self) -> Result<(), String> {
        let client = reqwest::Client::new();
        let request_builder = match self.method.to_uppercase().as_str() {
            "GET" => client.get(&self.url),
            "POST" => client.post(&self.url),
            "PUT" => client.put(&self.url),
            "DELETE" => client.delete(&self.url),
            "HEAD" => client.head(&self.url),
            _ => return Err(format!("Unsupported HTTP method: {}", self.method)),
        };

        let request = request_builder.build()
            .map_err(|e| format!("Failed to build HTTP request: {}", e))?;

        let timeout_duration = Duration::from_secs(self.timeout_seconds.unwrap_or(10)); // Default 10s timeout
        let response = timeout(timeout_duration, client.execute(request))
            .await
            .map_err(|_| format!("Request to {} timed out after {} seconds", self.url, timeout_duration.as_secs()))?
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        if response.status().as_u16() == self.expected_status {
            Ok(())
        } else {
            Err(format!(
                "Expected status {} but got {}",
                self.expected_status,
                response.status().as_u16()
            ))
        }
    }
}

impl ExecutableCheck for TcpCheck {
    fn name(&self) -> &str {
        &self.name
    }

    async fn execute(&self) -> Result<(), String> {
        let addr = format!("{}:{}", self.host, self.port);
        let timeout_duration = Duration::from_secs(self.timeout_seconds.unwrap_or(5)); // Default 5s timeout

        match timeout(timeout_duration, TcpStream::connect(&addr)).await {
            Ok(Ok(_stream)) => Ok(()), // Connection successful
            Ok(Err(e)) => Err(format!("Failed to connect to {}: {}", addr, e)),
            Err(_) => Err(format!("Connection to {} timed out after {} seconds", addr, timeout_duration.as_secs())),
        }
    }
}

impl ExecutableCheck for FileCheck {
    fn name(&self) -> &str {
        &self.name
    }

    // This is not truly async, but implementing the trait for uniformity.
    // In a real scenario, consider tokio::fs for async file operations if heavily I/O bound.
    async fn execute(&self) -> Result<(), String> {
        let path_str = self.path.to_string_lossy();
        if self.exists {
            if !self.path.exists() {
                return Err(format!("Path '{}' does not exist.", path_str));
            }
            if !self.path.metadata().map(|m| m.is_file() || m.is_dir()).unwrap_or(false) {
                return Err(format!("Path '{}' is not a file or directory.", path_str));
            }
        } else {
            if self.path.exists() {
                return Err(format!("Path '{}' unexpectedly exists.", path_str));
            }
            return Ok(()); // If we expect it not to exist and it doesn't, we're good.
        }

        if let Some(perms_str) = &self.permissions {
            let metadata = self.path.metadata()
                .map_err(|e| format!("Failed to get metadata for '{}': {}", path_str, e))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = metadata.permissions().mode();
                let mut required_perms = 0;
                if perms_str.contains('r') { required_perms |= 0o400; } // Read for owner
                if perms_str.contains('w') { required_perms |= 0o200; } // Write for owner
                if perms_str.contains('x') { required_perms |= 0o100; } // Execute for owner

                // Basic check: at least owner has the required permissions.
                // Could be extended to group/others, or specific octal modes.
                if (mode & required_perms) != required_perms {
                    return Err(format!(
                        "Path '{}' does not have required permissions '{}'. Current mode: {:o}",
                        path_str, perms_str, mode
                    ));
                }
            }
            #[cfg(not(unix))]
            {
                // Windows or other OS: simple check if read/write is generally allowed
                // This is a simplification; Windows permissions are more complex.
                if perms_str.contains('r') && metadata.permissions().readonly() {
                     return Err(format!("Path '{}' is not readable.", path_str));
                }
                // No easy way to check for 'w' or 'x' without trying to open/execute.
                // For 'w', can check if `fs::OpenOptions::new().write(true).open(&self.path)` succeeds.
                // For 'x', harder without trying to execute or specific OS APIs.
            }
        }
        Ok(())
    }
}

impl ExecutableCheck for EnvVarCheck {
    fn name(&self) -> &str {
        &self.name
    }

    // Not truly async.
    async fn execute(&self) -> Result<(), String> {
        match std::env::var(&self.var_name) {
            Ok(value) => {
                if let Some(pattern) = &self.pattern {
                    // TODO: Implement actual regex matching using the 'regex' crate.
                    // For now, this is a placeholder.
                    println!("  [WARN] Env Var Check '{}': Pattern matching is a placeholder. Value: '{}'", self.name, value);
                }
                Ok(())
            }
            Err(e) => {
                if self.required {
                    Err(format!("Environment variable '{}' is not set: {}", self.var_name, e))
                } else {
                    // Not required and not set, so it's fine.
                    Ok(())
                }
            }
        }
    }
}

impl ExecutableCheck for CommandCheck {
    fn name(&self) -> &str {
        &self.name
    }

    async fn execute(&self) -> Result<(), String> {
        let timeout_duration = Duration::from_secs(self.timeout_seconds.unwrap_or(60)); // Default 60s timeout

        let output = tokio::time::timeout(timeout_duration, async {
            tokio::process::Command::new(&self.command)
                .args(self.args.as_ref().unwrap_or(&Vec::new()))
                .output()
                .await
        })
        .await
        .map_err(|_| format!("Command '{}' timed out after {} seconds", self.command, timeout_duration.as_secs()))?;
        
        let output = output
            .map_err(|e| format!("Failed to execute command '{}': {}", self.command, e))?;


        if output.status.code() == Some(self.expected_exit_code) {
            Ok(())
        } else {
            let stderr_output = String::from_utf8_lossy(&output.stderr);
            Err(format!(
                "Command '{}' exited with status {:?}. Expected {}. Stderr:\n{}",
                self.command,
                output.status.code(),
                self.expected_exit_code,
                stderr_output
            ))
        }
    }
}
