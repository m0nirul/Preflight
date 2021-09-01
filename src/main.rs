use clap::Parser;
use std::path::PathBuf;

mod config;
mod checks;

/// Preflight: A Rust-powered command-line tool for declaratively verifying testing environment prerequisites.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the YAML/TOML configuration file.
    #[arg(short, long, value_name = "FILE")]
    config: PathBuf,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let config_path = args.config.to_string_lossy();
    let config = match config::load_config(&config_path) {
        Ok(cfg) => {
            println!("Successfully loaded configuration from '{}'.", config_path);
            cfg
        },
        Err(e) => {
            eprintln!("Error loading configuration: {}", e);
            std::process::exit(1);
        }
    };

    match checks::run_all_checks(&config).await {
        Ok(_) => {
            println!("\nAll Preflight checks passed successfully!");
            std::process::exit(0);
        },
        Err(failures) => {
            eprintln!("\n--- Preflight Checks FAILED ---");
            eprintln!("{} check(s) failed:", failures.len());
            for failure in failures {
                eprintln!("  - {}", failure);
            }
            eprintln!("\nResolve the above issues before running tests.");
            std::process::exit(1);
        }
    }
}
