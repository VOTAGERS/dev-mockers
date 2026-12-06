use crate::templates::laravel_cli::{
    DEFAULT_APP_NAME, ensure_tool, ensure_tool_with_args, resolve_laravel_cli,
};
use dialoguer::{Input, theme::ColorfulTheme};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn run() {
    println!("--- Laravel Go Project Generator (laravel new --go) ---");

    let project_name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Project Name")
        .default(DEFAULT_APP_NAME.to_string())
        .interact_text()
        .unwrap();

    let target_path: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Target Directory")
        .default("../".to_string())
        .interact_text()
        .unwrap();

    let target_dir = PathBuf::from(target_path);
    let path = target_dir.join(&project_name);

    if path.exists() {
        println!("Failed: '{}' already exists.", path.display());
        return;
    }

    let laravel = match resolve_laravel_cli() {
        Some(laravel) => laravel,
        None => {
            println!("Failed: Laravel CLI not found and automatic installation failed.");
            println!("Install it with: curl -fsSL https://laravel.com/install.sh | sh");
            println!("Or set LARAVEL_BIN to your laravel binary.");
            return;
        }
    };

    if !ensure_tool_with_args("go", &["version"]) || !ensure_tool("node") || !ensure_tool("git") {
        println!("Failed: Laravel for Go needs Go >= 1.27, Node.js, and Git.");
        println!("Go: https://go.dev/dl  Node.js: https://nodejs.org  Git: https://git-scm.com");
        return;
    }

    fs::create_dir_all(&target_dir).expect("Failed to create target directory");

    println!("Creating Laravel for Go project at: {:?}", path);
    println!("Using: {}", laravel.to_string_lossy());

    let status = Command::new(&laravel)
        .arg("new")
        .arg(&project_name)
        .arg("--go")
        .current_dir(&target_dir)
        .stdin(Stdio::null())
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("\nProject '{}' created successfully!", project_name);
            println!(
                "To run: cd {:?} && laravel migrate --no-interaction && laravel dev",
                path
            );
        }
        _ => {
            println!("Failed to generate Laravel for Go project.");
        }
    }
}
