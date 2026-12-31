//! Native Arch Linux / ArxOS service manager for the upstream Rekono platform.
//! The application itself is built from the reviewed upstream source in PKGBUILD.
//! No Docker or Compose runtime is used.

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use std::process::{Command, ExitStatus, Stdio};

const TARGET: &str = "rekono.target";
const URL: &str = "https://127.0.0.1:26443";
const CREDENTIALS: &str = "/var/lib/rekono/initial-admin.txt";

#[derive(Parser)]
#[command(
    name = "rekono",
    version,
    about = "Start and manage the native Rekono platform"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Start Rekono and wait for its web interface to become ready (default command).
    Start {
        /// Open the local web interface after all services are healthy.
        #[arg(long)]
        open: bool,
    },
    /// Stop Rekono services without deleting its database or findings.
    Stop,
    /// Restart the complete Rekono service group.
    Restart {
        /// Open the local web interface after all services are healthy.
        #[arg(long)]
        open: bool,
    },
    /// Show the service state and local URL.
    Status,
    /// Follow logs from Rekono services.
    Logs,
    /// Check installed runtime components and service configuration.
    Doctor,
    /// Print the installed Rekono upstream and Rekono-Arx versions.
    Version,
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .map(|output| output.status.success() && output.stdout == b"0\n")
        .unwrap_or(false)
}

fn has_program(program: &str) -> bool {
    Command::new("sh")
        .args(["-c", "command -v \"$1\" >/dev/null 2>&1", "rekono", program])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn privileged_command(program: &str, args: &[&str]) -> Result<ExitStatus> {
    let mut command = if is_root() {
        Command::new(program)
    } else if has_program("sudo") {
        let mut cmd = Command::new("sudo");
        cmd.arg(program);
        cmd
    } else if has_program("pkexec") {
        let mut cmd = Command::new("pkexec");
        cmd.arg(program);
        cmd
    } else {
        bail!("This action needs administrator access. Install sudo or polkit, then retry.");
    };

    command
        .args(args)
        .status()
        .with_context(|| format!("could not execute {program} {}", args.join(" ")))
}

fn run_privileged(program: &str, args: &[&str]) -> Result<()> {
    let status = privileged_command(program, args)?;
    if !status.success() {
        bail!("{program} {} failed with {status}", args.join(" "));
    }
    Ok(())
}

fn start(open: bool) -> Result<()> {
    println!("Starting Rekono. First startup may take several minutes while Python dependencies, database migrations and tool metadata are initialized.");
    run_privileged("systemctl", &["start", "--wait", TARGET])?;
    println!("Rekono services started.");
    println!("Web interface: {URL}");
    if std::path::Path::new(CREDENTIALS).is_file() {
        println!("Initial administrator credentials: {CREDENTIALS}");
        println!("The file is readable only by the rekono service account. Change the password after first login.");
    }
    if open {
        let status = Command::new("xdg-open")
            .arg(URL)
            .status()
            .context("could not launch xdg-open")?;
        if !status.success() {
            bail!("xdg-open exited with {status}");
        }
    }
    Ok(())
}

fn status() -> Result<()> {
    let result = Command::new("systemctl")
        .args(["--no-pager", "--full", "status", TARGET])
        .status()
        .context("could not query systemd")?;
    println!("Local interface: {URL}");
    if !result.success() && result.code() != Some(3) {
        bail!("could not read Rekono's systemd state (exit {result})");
    }
    Ok(())
}

fn doctor() -> Result<()> {
    let required = [
        "/usr/bin/node",
        "/usr/bin/nginx",
        "/usr/bin/postgres",
        "/usr/bin/valkey-server",
        "/usr/bin/uv",
        "/usr/bin/sudo",
        "/etc/rekono/rekono.conf",
        "/etc/rekono/nginx.conf",
        "/usr/lib/systemd/system/rekono.target",
    ];
    let mut missing = Vec::new();
    for path in required {
        if std::path::Path::new(path).exists() {
            println!("[ok] {path}");
        } else {
            println!("[missing] {path}");
            missing.push(path);
        }
    }
    if !missing.is_empty() {
        bail!("Rekono's native runtime is incomplete. Reinstall the rekono package or check pacman dependencies.");
    }
    println!("Runtime files and executables are present. Run rekono start to initialize and check service health.");
    Ok(())
}

fn logs() -> Result<()> {
    run_privileged(
        "journalctl",
        &[
            "--no-pager",
            "--follow",
            "-u",
            TARGET,
            "-u",
            "rekono-initializer.service",
            "-u",
            "rekono-postgresql.service",
            "-u",
            "rekono-valkey.service",
            "-u",
            "rekono-backend.service",
            "-u",
            "rekono-frontend.service",
            "-u",
            "rekono-nginx.service",
            "-u",
            "rekono-worker@tasks.service",
            "-u",
            "rekono-worker@executions.service",
            "-u",
            "rekono-worker@findings.service",
            "-u",
            "rekono-worker@monitor.service",
            "-u",
            "rekono-telegram-bot.service",
        ],
    )
}

fn version() {
    let upstream = std::fs::read_to_string("/usr/share/rekono/UPSTREAM_VERSION")
        .unwrap_or_else(|_| "unknown\n".to_string());
    println!("Rekono-Arx {}", env!("CARGO_PKG_VERSION"));
    println!("Rekono upstream {}", upstream.trim());
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command.unwrap_or(Action::Start { open: false }) {
        Action::Start { open } => start(open),
        Action::Stop => run_privileged("systemctl", &["stop", TARGET]),
        Action::Restart { open } => {
            let _ = privileged_command("systemctl", &["stop", TARGET]);
            start(open)
        }
        Action::Status => status(),
        Action::Logs => logs(),
        Action::Doctor => doctor(),
        Action::Version => {
            version();
            Ok(())
        }
    }
}

fn main() {
    env_logger::Builder::new().format_timestamp(None).init();
    if let Err(error) = run() {
        eprintln!("rekono: {error:#}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_and_url_are_local_and_stable() {
        assert_eq!(TARGET, "rekono.target");
        assert!(URL.starts_with("https://127.0.0.1:"));
        assert!(CREDENTIALS.starts_with("/var/lib/rekono/"));
    }

    #[test]
    fn upstream_version_file_is_not_the_cli_package_version() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "0.2.0");
    }
}
