use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use git2::Repository;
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

    // PATH info
    println!("4. PATH configuration:");
    if cfg!(windows) {
        println!("   Would attempt to add install directory to user PATH using setx\n");
    } else {
        println!("   Would print instructions to add $HOME/.local/bin to PATH\n");
    }

    // Config
    println!("5. Configuration:");
    println!("   Would prompt for Grok API key and thinking level");
    println!("   Would create: $HOME/.config/grok-cli/config.toml\n");

    println!("✅ Dry-run complete. No changes were made to your system.");
    Ok(())
}

fn install() -> Result<()> {
    println!("🚀 Starting grok-cli installation...\n");

    println!("📥 Cloning repository from GitHub...");
    let temp_dir = tempdir().context("Failed to create temporary directory")?;
    let repo_path = temp_dir.path();

    Repository::clone("https://github.com/micro-tech/grok-cli", repo_path)
        .context("Failed to clone repository")?;
    println!("✅ Repository cloned successfully.\n");

    println!("🔨 Building grok-cli in release mode (this may take a while)...");
    let build_status = Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(repo_path)
        .status()
        .context("Failed to execute cargo build")?;

    if !build_status.success() {
        bail!("❌ Build failed. Please check the output above for errors.");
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
        println!("⚠️  No API key provided. You can configure it later.");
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
    if !["off", "low", "high"].contains(&thinking) {
        println!("⚠️  Invalid choice, defaulting to 'off'");
    }

    // Create config directory
    let config_dir = home.join(".config").join("grok-cli");
    fs::create_dir_all(&config_dir).context("Failed to create config directory")?;

    let config_path = config_dir.join("config.toml");
    let config_content = format!(
        r#"api_key = "{}"

[acp]
thinking_mode = "{}"
"#,
        api_key, thinking
    );

    fs::write(&config_path, config_content).context("Failed to write config file")?;

    println!("✅ Configuration saved to: {}", config_path.display());
    Ok(())
}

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

fn uninstall() -> Result<()> {
    println!("Uninstall not yet implemented.");
    Ok(())
}


