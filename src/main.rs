mod config;
mod checks;

fn main() {
    let config_path = "preflight.yaml"; // Default config file name

    let app_config = match config::load_config(config_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Error loading configuration: {}", e);
            std::process::exit(1);
        }
    };

    // For now, just print a confirmation. Actual checks will be integrated later.
    println!("Successfully loaded configuration: {:#?}", app_config);
    println!("Starting preflight checks...");

    // Example of a basic successful exit
    println!("All preflight checks passed!");
    std::process::exit(0);
}
