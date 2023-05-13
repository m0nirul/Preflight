use clap::Parser;
use std::path::PathBuf;

mod config;
mod checks;

/// Preflight: Declaratively verify testing environment prerequisites.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the Preflight configuration file (TOML format).
    #[arg(short, long, default_value = "preflight.toml")]
    config: PathBuf,
}

fn main() {
    let args = Args::parse();

    match config::Config::load(&args.config) {
        Ok(cfg) => {
            println!("Preflight configuration loaded successfully:");
            println!("  Name: {}", cfg.name);
            // TODO: Proceed with executing checks based on `cfg`
        },
        Err(e) => {
            // Use the detailed ConfigError for user-friendly diagnostics.
            eprintln!("Error: Failed to load configuration.");
            eprintln!("Reason: {}", e);
            std::process::exit(1);
        }
    }
}
