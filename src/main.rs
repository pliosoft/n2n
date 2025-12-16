use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <package-name>", args[0]);
        eprintln!("Install npm packages via nix using node2nix");
        return ExitCode::from(1);
    }

    let package_name = &args[1];

    // Validate package name to prevent injection attacks
    if !is_valid_package_name(package_name) {
        eprintln!("Error: Invalid package name '{}'", package_name);
        eprintln!("Package names must contain only alphanumeric characters, @, /, -, _, and .");
        return ExitCode::from(1);
    }

    match install_package(package_name) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {}", e);
            ExitCode::from(1)
        }
    }
}

/// Validate npm package name to prevent shell injection
fn is_valid_package_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 214 {
        return false;
    }

    // Allow scoped packages (@scope/name) and regular packages
    // Valid chars: alphanumeric, @, /, -, _, .
    name.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '/' | '-' | '_' | '.'))
}

fn install_package(package_name: &str) -> Result<(), String> {
    // Create temp directory
    let temp_base = PathBuf::from("/tmp/nix-npm-install");
    let temp_dir = temp_base.join(package_name.replace('/', "_"));

    fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Failed to create temp directory: {}", e))?;

    // Create input JSON file for node2nix
    let input_file = temp_dir.join("node-packages.json");
    let json_content = format!("[\"{}\"]", package_name);

    {
        let mut file = fs::File::create(&input_file)
            .map_err(|e| format!("Failed to create input file: {}", e))?;
        file.write_all(json_content.as_bytes())
            .map_err(|e| format!("Failed to write input file: {}", e))?;
    }

    println!("Generating nix expressions for '{}'...", package_name);

    // Run node2nix with nodejs 22 (nodejs_14 is removed from nixpkgs)
    let node2nix_status = Command::new("node2nix")
        .arg("--nodejs-18")
        .arg("--input")
        .arg(&input_file)
        .current_dir(&temp_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Failed to run node2nix: {} (is node2nix installed?)", e))?;

    if !node2nix_status.success() {
        return Err(format!(
            "node2nix failed with exit code: {:?}",
            node2nix_status.code()
        ));
    }

    println!("Installing package...");

    // Run nix-env --install with attribute
    // Use -I to provide nixpkgs for pure flake environments
    // For scoped packages like @scope/name, the attr is the full name quoted
    let nix_env_status = Command::new("nix-env")
        .arg("-I")
        .arg("nixpkgs=flake:nixpkgs")
        .arg("--install")
        .arg("--file")
        .arg(".")
        .arg("--attr")
        .arg(format!("\"{}\"", package_name))
        .current_dir(&temp_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("Failed to run nix-env: {}", e))?;

    if !nix_env_status.success() {
        return Err(format!(
            "nix-env failed with exit code: {:?}",
            nix_env_status.code()
        ));
    }

    println!("Successfully installed '{}'", package_name);
    Ok(())
}
