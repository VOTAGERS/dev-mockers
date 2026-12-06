use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const DEFAULT_APP_NAME: &str = "votagers-engineering-tools";

pub fn find_laravel_cli() -> Option<OsString> {
    if let Some(laravel) = std::env::var_os("LARAVEL_BIN")
        && is_laravel_cli(&laravel)
    {
        return Some(laravel);
    }

    if is_laravel_cli(OsStr::new("laravel")) {
        return Some(OsString::from("laravel"));
    }

    if let Some(home) = std::env::var_os("HOME") {
        let fallback = PathBuf::from(home)
            .join(".laravel")
            .join("bin")
            .join("laravel");
        if fallback.is_file() && is_laravel_cli(fallback.as_os_str()) {
            return Some(fallback.into_os_string());
        }
    }

    None
}

pub fn install_laravel_cli() -> bool {
    println!("Laravel CLI not found; installing via https://laravel.com/install.sh");

    let status = Command::new("sh")
        .arg("-c")
        .arg("curl -fsSL https://laravel.com/install.sh | sh")
        .status();

    matches!(status, Ok(s) if s.success())
}

pub fn is_laravel_cli(laravel: &OsStr) -> bool {
    match Command::new(laravel).arg("--version").output() {
        Ok(output) => {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout).starts_with("Laravel CLI")
        }
        Err(_) => false,
    }
}

pub fn ensure_tool(tool: &str) -> bool {
    ensure_tool_with_args(tool, &["--version"])
}

pub fn ensure_tool_with_args(tool: &str, args: &[&str]) -> bool {
    Command::new(tool)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn resolve_laravel_cli() -> Option<OsString> {
    match find_laravel_cli() {
        Some(laravel) => Some(laravel),
        None => install_laravel_cli().then(find_laravel_cli).flatten(),
    }
}
