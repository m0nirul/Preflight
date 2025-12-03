use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Represents an error that occurred during a check.
/// In a real project, this would likely be in its own module (e.g., `src/error.rs`)
/// or `src/lib.rs`. For this incremental commit, we'll define it here for context.
#[derive(Debug)]
pub enum CheckError {
    ConfigError(String),
    IoError(String),
    NetworkError(String),
    CommandError { stdout: String, stderr: String, code: Option<i32> },
    ValidationError(String),
}

/// A common trait for all checks that can be performed.
/// In a real project, this would likely be in its own module or `src/lib.rs`.
/// For this incremental commit, we'll define it here for context.
pub trait Check {
    fn run(&self) -> Result<(), CheckError>;
}

// --- Specific Check Implementations ---

/// Checks for file or directory existence and permissions.
#[derive(Debug)]
pub struct FileCheck {
    pub path: PathBuf,
    pub exists: Option<bool>,      // True if path must exist, false if it must not exist
    pub is_file: Option<bool>,     // True if path must be a file, false if it must be a directory
    pub is_dir: Option<bool>,      // True if path must be a directory, false if it must be a file
    pub readable: Option<bool>,    // True if path must be readable
    pub writable: Option<bool>,    // True if path must be writable
    pub executable: Option<bool>,  // True if path must be executable (Unix-like systems only)
}

impl Check for FileCheck {
    fn run(&self) -> Result<(), CheckError> {
        let path = &self.path;

        // Check existence first, as other checks (permissions, type) depend on it.
        if let Some(should_exist) = self.exists {
            match fs::metadata(path) {
                Ok(metadata) => {
                    // Path exists
                    if !should_exist {
                        return Err(CheckError::IoError(format!(
                            "File check failed: Path '{}' exists but was expected NOT to exist.",
                            path.display()
                        )));
                    }

                    // Check if it's a file/directory if specified
                    if let Some(expect_file) = self.is_file {
                        if metadata.is_file() != expect_file {
                            return Err(CheckError::IoError(format!(
                                "File check failed: Path '{}' is a {} but was expected to be a {}.",
                                path.display(),
                                if metadata.is_file() { "file" } else { "directory" },
                                if expect_file { "file" } else { "directory" }
                            )));
                        }
                    }
                    if let Some(expect_dir) = self.is_dir {
                        if metadata.is_dir() != expect_dir {
                            return Err(CheckError::IoError(format!(
                                "File check failed: Path '{}' is a {} but was expected to be a {}.",
                                path.display(),
                                if metadata.is_dir() { "directory" } else { "file" },
                                if expect_dir { "directory" } else { "file" }
                            )));
                        }
                    }

                    // TODO: Implement actual permission checks (readable, writable, executable)
                    // These are more complex and often OS-dependent. 
                    // A proper implementation would need to check specific permission bits
                    // or attempt operations (e.g., open for writing) for more robust checks.

                }
                Err(e) => match e.kind() {
                    io::ErrorKind::NotFound => {
                        if should_exist {
                            return Err(CheckError::IoError(format!(
                                "File check failed: Path '{}' does not exist but was expected to exist.",
                                path.display()
                            )));
                        }
                    }
                    io::ErrorKind::PermissionDenied => {
                        // This means the path might exist, but we don't have permission to stat it.
                        // This provides a more specific error than just "not found".
                        return Err(CheckError::IoError(format!(
                            "File check failed: Permission denied when accessing path '{}': {}.",
                            path.display(),
                            e
                        )));
                    }
                    _ => {
                        // Other I/O errors
                        return Err(CheckError::IoError(format!(
                            "File check failed: Failed to access path '{}': {}.",
                            path.display(),
                            e
                        )));
                    }
                },
            }
        }

        // Further permission checks for `readable`, `writable`, `executable` would go here.
        // For this fix, the primary focus is on robustly handling the `exists` check
        // and providing clear diagnostics for common I/O errors during metadata access.

        Ok(())
    }
}
