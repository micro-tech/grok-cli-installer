# grok-cli-installer

A cross-platform installer for the [grok-cli](https://github.com/micro-tech/grok-cli) tool.

This installer clones the repository, builds it in release mode, installs the binary, updates your PATH (on Windows), copies documentation, and sets up the configuration file with your Grok API key.

## Features

- ✅ Cross-platform support (Windows, Linux, macOS)
- ✅ Automatic cloning and release build
- ✅ Installs binary to `~/.local/bin`
- ✅ Copies documentation (README, CHANGELOG, docs/)
- ✅ Updates Windows user PATH automatically
- ✅ Interactive configuration setup (API key + thinking level)
- ✅ Dry-run mode via the `test` subcommand
- ✅ Uses a complete default `config.toml` template (preserves Bayes, context, and other settings)

## Installation

### From Source

```bash
git clone https://github.com/your-org/grok-cli-installer
cd grok-cli-installer
cargo build --release
```

The binary will be located at `target/release/grok-cli-installer`.

### Running the Installer

```bash
# Full installation
cargo run --bin grok-cli-installer -- install

# Or after building:
./target/release/grok-cli-installer install
```

During installation you will be prompted for:
- Your Grok API key (`xai-...`)
- Preferred thinking level (`off`, `low`, or `high`)

## Usage

### Commands

| Command     | Description                              |
|-------------|------------------------------------------|
| `install`   | Perform a full installation              |
| `test`      | Dry-run mode (shows what would happen)   |
| `uninstall` | Uninstall grok-cli (not yet implemented) |

### Dry-Run Mode

```bash
cargo run --bin grok-cli-installer -- test
```

This is useful for previewing the installation steps without making any changes.

## What Gets Installed

| Component       | Location                              |
|-----------------|---------------------------------------|
| Binary          | `~/.local/bin/grok-cli`               |
| Documentation   | `~/.local/share/grok-cli/`            |
| Configuration   | `~/.config/grok-cli/config.toml`      |

The configuration file includes all necessary settings (including Bayes filtering, context management, etc.) and only replaces your API key and chosen thinking mode.

## Requirements

- Rust toolchain (stable)
- Git
- Internet connection (to clone the repository)

## Platform Notes

- **Windows**: The installer attempts to add the install directory to your user PATH using `setx`. You may need to restart your terminal after installation.
- **Linux / macOS / WSL**: You may need to add `~/.local/bin` to your PATH manually if it isn't already.

## Development

```bash
# Run tests
cargo test

# Build in debug mode
cargo build

# Run with a specific subcommand
cargo run -- install
cargo run -- test
```

## License

This project is licensed under the same terms as grok-cli.