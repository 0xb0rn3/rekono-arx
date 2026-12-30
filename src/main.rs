//! rekono-arx: the arx-pub-db buildable source behind `arx pub install rekono`.
//!
//! This crate itself does nothing security-sensitive beyond cloning a pinned commit and
//! shelling out to `docker compose`. All actual pentesting logic lives upstream at
//! https://github.com/pablosnt/rekono (GPL-3.0, Pablo Santiago Lopez). This wrapper exists
//! so the arx package manager has a Rust source it can build, and so the resulting `rekono`
//! binary can install/launch/tear down that upstream stack from a verified revision.
//!
//! Usage:
//!     rekono install            # clone the pinned commit, verify it checked out exactly
//!     rekono up                 # docker compose up -d (first run pulls images; builds the stack)
//!     rekono status             # docker compose ps
//!     rekono logs [service]     # docker compose logs -f [service]
//!     rekono down               # docker compose stop
//!     rekono verify             # re-check the clone still matches the pinned commit
//!     rekono uninstall [--purge]  # docker compose down [-v] and delete the clone
//!
//! Requirements: git, Docker with the Compose plugin, and a running Docker daemon.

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
    about = "Build and launch Rekono (pablosnt/rekono) from a pinned, verified source commit",
    long_about = None
)]
struct Cli {
    /// Verbose (debug-level) logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Timeout, in seconds, for subprocess calls that aren't expected to stream output
    /// (clone, checkout, compose up/down). First-run image pulls can be slow.
    #[arg(long, global = true, default_value_t = 1800)]
    timeout: u64,

    /// Where the pinned rekono source lives. Defaults to
    /// $XDG_DATA_HOME/rekono-arx/rekono (or ~/.local/share/rekono-arx/rekono).
    #[arg(long, global = true)]
    dest: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Clone the pinned rekono commit and verify it checked out exactly (fail-closed)
    Install {
        /// Override the pinned commit. For local testing only; this breaks the
        /// arx-pub-db "verify" guarantee and should never be used for the published entry.
        #[arg(long)]
        commit: Option<String>,
    },
    /// Build (pull images on first run) and start the rekono stack
    Up {
        /// executions-worker replica count, matching rekono's own Quick Start guidance
        #[arg(long, default_value_t = 5)]
        workers: u32,
    },
    /// Stop the rekono containers without removing them or their data
    Down,
    /// Show container status for the rekono stack (`docker compose ps`)
    Status,
    /// Stream logs from the rekono stack, optionally for a single service
    Logs {
        /// Compose service name, e.g. backend, frontend, executions-worker
        service: Option<String>,
    },
    /// Re-check that the cloned source still matches the pinned commit
    Verify,
    /// Stop the stack and delete the cloned source
    Uninstall {
        /// Also remove docker volumes (database, nginx TLS material, wordlists, ...)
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
                "installed rekono {} at {} -- run `rekono up` next",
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
            log::info!("rekono is starting -- check `rekono status` or `rekono logs`");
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
