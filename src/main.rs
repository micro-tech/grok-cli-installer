//! grok-cli-installer
//!
//! A cross-platform installer for the `grok-cli` tool.
//! It clones the repository, builds it in release mode,
//! installs the binary, updates PATH (on Windows), and sets up configuration.

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tempfile::tempdir;

#[derive(Parser)]
#[command(name = "grok-cli-installer")]
#[command(about = "Installer for grok-cli")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install grok-cli
    Install,
    /// Test installation (dry-run, no changes made)
    Test,
    /// Uninstall grok-cli
    Uninstall,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Install => install()?,
        Commands::Test => test()?,
        Commands::Uninstall => uninstall()?,
    }

    Ok(())
}

/// Runs a dry-run simulation of the installation process.
/// Prints what would happen without making any changes to the system.
fn test() -> Result<()> {
    println!("🧪 Running installation test (dry-run mode)\n");
    println!("The following actions would be performed:\n");

    // Simulate clone
    println!("1. Clone repository:");
    println!("   https://github.com/micro-tech/grok-cli");
    println!("   → Into a temporary directory\n");

    // Simulate build
    println!("2. Build grok-cli:");
    println!("   cd <temp-dir>");
    println!("   cargo build --release\n");

    // Determine binary name
    let binary_name = if cfg!(windows) {
        "grok-cli.exe"
    } else {
        "grok-cli"
    };

    // Simulate install location
    println!("3. Install binary:");
    if cfg!(windows) {
        println!("   Target: %LOCALAPPDATA%\\Programs\\grok-cli\\{}", binary_name);
    } else {
        println!("   Target: $HOME/.local/bin/{}", binary_name);
    }
    println!();

    // Docs
    println!("4. Copy documentation:");
    println!("   README.md, CHANGELOG.md, docs/ → $HOME/.local/share/grok-cli/\n");

    // PATH info
    println!("5. PATH configuration:");
    if cfg!(windows) {
        println!("   Would attempt to add install directory to user PATH using setx\n");
    } else {
        println!("   Would print instructions to add $HOME/.local/bin to PATH\n");
    }

    // Config
    println!("6. Configuration:");
    println!("   Would prompt for Grok API key and thinking level");
    println!("   Would create: $HOME/.config/grok-cli/config.toml\n");

    println!("✅ Dry-run complete. No changes were made to your system.");
    Ok(())
}

/// Main installation function.
/// Clones the grok-cli repository, builds it in release mode,
/// installs the binary to ~/.local/bin (or equivalent on Windows),
/// updates PATH if needed, and sets up the configuration file.
fn install() -> Result<()> {
    println!("🚀 Starting grok-cli installation...\n");

    println!("📥 Cloning repository from GitHub...");
    let temp_dir = tempdir().context("Failed to create temporary directory")?;
    let repo_path = temp_dir.path();

    let clone_status = Command::new("git")
        .args(["clone", "--depth", "1", "https://github.com/micro-tech/grok-cli", "."])
        .current_dir(repo_path)
        .status()
        .context("Failed to execute git clone")?;

    if !clone_status.success() {
        bail!("git clone failed with exit code: {:?}", clone_status.code());
    }
    println!("✅ Repository cloned successfully.\n");

    println!("🔨 Building grok-cli in release mode (this may take a while)...");
    let build_status = Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(repo_path)
        .status()
        .context("Failed to execute cargo build")?;

    if !build_status.success() {
        bail!(
            "❌ Build failed with exit code: {:?}. Check cargo output above for details.",
            build_status.code()
        );
    }
    println!("✅ Build completed successfully.\n");

    // === Determine binary name ===
    let binary_name = if cfg!(windows) {
        "grok-cli.exe"
    } else {
        "grok-cli"
    };

    let built_binary = repo_path.join("target").join("release").join(binary_name);

    if !built_binary.exists() {
        bail!("❌ Built binary not found at expected location: {:?}", built_binary);
    }

    // === Install directory ===
    let home = dirs::home_dir().context("Could not determine home directory")?;
    let install_dir = home.join(".local").join("bin");
    fs::create_dir_all(&install_dir).context("Failed to create install directory")?;

    let install_path = install_dir.join(binary_name);
    fs::copy(&built_binary, &install_path)
        .context("Failed to copy binary to install location")?;

    println!("📦 Installed grok-cli to: {}", install_path.display());

    // === Copy documentation ===
    println!("\n📄 Copying documentation...");
    let docs_target = home.join(".local").join("share").join("grok-cli");
    fs::create_dir_all(&docs_target).ok();

    // Copy common doc files if they exist
    let doc_files = ["README.md", "CHANGELOG.md", "LICENSE"];
    for file in &doc_files {
        let src = repo_path.join(file);
        if src.exists() {
            if let Err(e) = fs::copy(&src, docs_target.join(file)) {
                println!("⚠️  Could not copy {}: {}", file, e);
            } else {
                println!("   ✓ Copied {}", file);
            }
        }
    }

    // Copy docs/ directory if present
    let docs_dir = repo_path.join("docs");
    if docs_dir.exists() {
        let target_docs = docs_target.join("docs");
        if let Err(e) = copy_dir_recursive(&docs_dir, &target_docs) {
            println!("⚠️  Could not copy docs/ directory: {}", e);
        } else {
            println!("   ✓ Copied docs/ directory");
        }
    }

    // === PATH handling ===
    if cfg!(windows) {
        add_to_windows_path(&install_dir)?;
    } else {
        println!("\nℹ️  Make sure `{}` is in your PATH.", install_dir.display());
        println!("   You can add it by running:");
        println!("   export PATH=\"$HOME/.local/bin:$PATH\"");
    }

    // === Configure API Key + Thinking Level ===
    setup_configuration(&home)?;

    println!("\n🎉 Installation complete! You can now run `grok-cli`.");
    Ok(())
}

/// Sets up the grok-cli configuration file (~/.config/grok-cli/config.toml).
/// Prompts the user for their API key and preferred thinking mode.
fn setup_configuration(home: &PathBuf) -> Result<()> {
    use std::io::{self, Write};

    println!("\n⚙️  Configuration Setup");

    // Ask for API key
    print!("Please enter your Grok API key (starts with xai-): ");
    io::stdout().flush().ok();

    let mut api_key = String::new();
    io::stdin().read_line(&mut api_key).context("Failed to read API key")?;
    let api_key = api_key.trim().to_string();

    if api_key.is_empty() {
        println!("⚠️  No API key provided. You can configure it later by editing the config file.");
        return Ok(());
    }

    // Ask for thinking level
    println!("\nThinking level options:");
    println!("  off  - Standard response (fastest)");
    println!("  low  - Light reasoning");
    println!("  high - Deep reasoning (most thorough)");

    print!("Choose thinking level [off]: ");
    io::stdout().flush().ok();

    let mut thinking = String::new();
    io::stdin().read_line(&mut thinking).ok();
    let thinking = thinking.trim();
    let thinking = if thinking.is_empty() { "off" } else { thinking };

    // Validate
    let thinking = if thinking.is_empty() {
        "off"
    } else if ["off", "low", "high"].contains(&thinking) {
        thinking
    } else {
        println!("⚠️  Invalid choice, defaulting to 'off'");
        "off"
    };

    // Create config directory
    let config_dir = home.join(".config").join("grok-cli");
    fs::create_dir_all(&config_dir).context("Failed to create config directory")?;

    let config_path = config_dir.join("config.toml");

    // Use a proper default config template with all necessary settings.
    // We only replace the api_key and thinking_mode.
    let default_config = r#"api_key = "API_KEY_PLACEHOLDER"

[acp]
thinking_mode = "THINKING_PLACEHOLDER"
max_tokens = 4000
temperature = 0.7

[context]
max_context_length = 100000
preserve_recent = 10

[bayes]
enabled = true
learning_rate = 0.1
confidence_threshold = 0.75
"#;

    let config_content = default_config
        .replace("API_KEY_PLACEHOLDER", &api_key)
        .replace("THINKING_PLACEHOLDER", thinking);

    fs::write(&config_path, config_content).context("Failed to write config file")?;

    println!("✅ Configuration saved to: {}", config_path.display());
    Ok(())
}

/// Attempts to add the installation directory to the Windows user PATH
/// using the `setx` command.
fn add_to_windows_path(install_dir: &PathBuf) -> Result<()> {
    println!("\n🔧 Adding install directory to Windows PATH...");

    let path_str = install_dir.to_string_lossy().to_string();

    // Use setx to add to user PATH
    let output = Command::new("setx")
        .args(["PATH", &format!("%PATH%;{}", path_str)])
        .output()
        .context("Failed to run setx command")?;

    if output.status.success() {
        println!("✅ Successfully added to PATH.");
        println!("   Please restart your terminal for the change to take effect.");
    } else {
        println!("⚠️  Could not automatically add to PATH.");
        println!("   Please manually add this folder to your PATH: {}", path_str);
    }

    Ok(())
}

/// Recursively copies a directory and its contents.
fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

fn uninstall() -> Result<()> {
    println!("Uninstall not yet implemented.");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_binary_name_logic() {
        let _name = if cfg!(windows) {
            "grok-cli.exe"
        } else {
            "grok-cli"
        };
    }

    #[test]
    fn test_thinking_level_validation() {
        let valid = ["off", "low", "high"];
        assert!(valid.contains(&"off"));
        assert!(valid.contains(&"low"));
        assert!(valid.contains(&"high"));
        assert!(!valid.contains(&"invalid"));
    }

    #[test]
    fn test_config_content_format() {
        let api_key = "xai-test123";
        let thinking = "high";

        let default_config = r#"api_key = "API_KEY_PLACEHOLDER"

[acp]
thinking_mode = "THINKING_PLACEHOLDER"
max_tokens = 4000
temperature = 0.7

[context]
max_context_length = 100000
preserve_recent = 10

[bayes]
enabled = true
learning_rate = 0.1
confidence_threshold = 0.75
"#;

        let config_content = default_config
            .replace("API_KEY_PLACEHOLDER", &api_key)
            .replace("THINKING_PLACEHOLDER", thinking);

        assert!(config_content.contains(r#"api_key = "xai-test123""#));
        assert!(config_content.contains(r#"thinking_mode = "high""#));
        assert!(config_content.contains("bayes"));
        assert!(config_content.contains("enabled = true"));
    }
}


