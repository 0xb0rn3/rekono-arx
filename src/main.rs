//! rekono-arx: Arch Linux and ArxOS integration for the official Rekono toolkit.
//!
//! The upstream Rekono application remains at https://github.com/pablosnt/rekono.
//! This Rust CLI provides an Arch-family packaging/integration layer: it clones the
//! reviewed upstream revision, verifies the exact commit, and manages its Docker Compose
//! stack. The binary and Arx community package target are both named "rekono".
//!
//! Requirements: git, Docker Engine with the Compose plugin, and a running daemon.

mod compose;
mod config;
mod repo;
mod util;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use clap::{Parser, Subcommand};
use log::LevelFilter;

#[derive(Parser)]
#[command(
    name = "rekono",
    version,
    about = "Run the official Rekono toolkit on Arch Linux and ArxOS",
    long_about = None
)]
struct Cli {
    /// Verbose (debug-level) logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Timeout, in seconds, for subprocess calls that are not expected to stream output
    /// (clone, checkout, compose up/down). First-run image pulls can be slow.
    #[arg(long, global = true, default_value_t = 1800)]
    timeout: u64,

    /// Where the pinned upstream source lives. Defaults to
    /// $XDG_DATA_HOME/rekono-arx/rekono (or ~/.local/share/rekono-arx/rekono).
    #[arg(long, global = true)]
    dest: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Clone the pinned upstream Rekono commit and verify it checked out exactly
    Install {
        /// Override the pinned commit. For local testing only; this breaks the
        /// registry source-pin guarantee and should not be used for the published package.
        #[arg(long)]
        commit: Option<String>,
    },
    /// Start the upstream Rekono stack using Docker Compose
    Up {
        /// Execution worker replica count, matching upstream Quick Start guidance
        #[arg(long, default_value_t = 5)]
        workers: u32,
    },
    /// Stop the Rekono containers without removing them or their persistent data
    Down,
    /// Show container status for the upstream Rekono stack
    Status,
    /// Follow logs from the upstream stack, optionally for one service
    Logs {
        /// Compose service name, e.g. backend, frontend, executions-worker
        service: Option<String>,
    },
    /// Re-check that the local checkout still matches the pinned upstream commit
    Verify,
    /// Stop the stack and delete the local upstream checkout
    Uninstall {
        /// Also remove Docker volumes (database, nginx TLS material, wordlists, ...)
        #[arg(long)]
        purge: bool,
    },
}

fn init_logging(verbose: bool) {
    let level = if verbose {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    env_logger::Builder::new()
        .filter_level(level)
        .format_target(false)
        .format_timestamp(None)
        .init();
}

fn resolve_dest(cli: &Cli) -> Result<PathBuf> {
    match &cli.dest {
        Some(d) => Ok(d.clone()),
        None => config::default_install_dir(),
    }
}

fn run(cli: Cli) -> Result<()> {
    let timeout = Duration::from_secs(cli.timeout);
    let dest = resolve_dest(&cli)?;

    match &cli.command {
        Command::Install { commit } => {
            util::ensure_available("git", &["--version"], "Install git and put it on PATH.")?;
            let pin = commit.as_deref().unwrap_or(config::REKONO_PINNED_COMMIT);
            repo::clone_and_pin(config::REKONO_REPO_URL, pin, &dest, timeout)?;
            log::info!(
                "installed upstream Rekono {} at {} -- run rekono up next",
                config::REKONO_PINNED_TAG,
                dest.display()
            );
            Ok(())
        }
        Command::Up { workers } => {
            util::ensure_available(
                "docker",
                &["compose", "version"],
                "Install Docker with the Compose plugin and make sure the daemon is running.",
            )?;
            compose::up(&dest, *workers, timeout)?;
            log::info!("Rekono is starting -- check rekono status or rekono logs");
            Ok(())
        }
        Command::Down => compose::down(&dest, timeout),
        Command::Status => compose::status(&dest),
        Command::Logs { service } => compose::logs(&dest, service.as_deref()),
        Command::Verify => repo::verify_pinned(&dest, config::REKONO_PINNED_COMMIT),
        Command::Uninstall { purge } => compose::uninstall(&dest, *purge, timeout),
    }
}

fn main() {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    if let Err(err) = run(cli) {
        log::error!("{err:#}");
        std::process::exit(1);
    }
}
