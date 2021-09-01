# Preflight

Preflight is a Rust-powered command-line tool designed to declaratively verify testing environment prerequisites. It prevents confusing test failures by ensuring all necessary environmental conditions (like service availability, file paths, or environment variables) are met before your test suites run.

## Features

*   **Declarative Configuration**: Define checks using simple YAML or TOML files.
*   **HTTP/TCP Health Checks**: Verify external service availability and responsiveness.
*   **File & Directory Validation**: Ensure critical files or directories exist and have correct permissions.
*   **Environment Variable Checks**: Validate presence and even pattern-match environment variables.
*   **Custom Command Execution**: Run custom scripts or commands and check their exit codes.
*   **Clear Diagnostics**: Receive actionable feedback on failed checks.

## Installation

### Prerequisites

*   **Rust**: If you don't have Rust installed, you can get it from [rustup.rs](https://rustup.rs/):
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```
    Follow the on-screen instructions.

### Building from Source

1.  Clone the repository:
    ```bash
    git clone https://github.com/your-username/preflight.git
    cd preflight
    ```
2.  Build the project:
    ```bash
    cargo build --release
    ```
    The executable will be located at `./target/release/preflight`.

### Installing via Cargo (Recommended)

```bash
cargo install --path . # If you are in the project root
# Or, if published to crates.io (future):
# cargo install preflight
```

## Usage

First, create a configuration file (e.g., `preflight_config.yaml`) defining your checks:

```yaml
# preflight_config.yaml
http_checks:
  - name: Backend API Health
    url: http://localhost:8080/health
    expected_status: 200
    timeout_seconds: 5

tcp_checks:
  - name: Database Connection
    host: 127.0.0.1
    port: 5432
    timeout_seconds: 3

file_checks:
  - name: Required Log Directory
    path: /var/log/my_app
    exists: true
  - name: Configuration File
    path: /etc/my_app/config.prod.yml
    exists: true
    permissions: r # Check if readable

env_var_checks:
  - name: Database URL variable
    var_name: DATABASE_URL
    required: true
    pattern: "^postgres://.*$" # Optional regex pattern

command_checks:
  - name: Docker daemon running
    command: docker
    args: ["info"]
    expected_exit_code: 0
```

Then, run Preflight with your configuration:

```bash
preflight --config preflight_config.yaml
```

Preflight will execute all defined checks. If any check fails, it will report the issues and exit with a non-zero status code. If all checks pass, it exits with a zero status code, allowing it to be integrated easily into CI/CD pipelines or pre-test scripts.

## Contributing

Contributions are welcome! Please feel free to open issues or submit pull requests.

## License

This project is licensed under the MIT License.
