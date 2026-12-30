use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::util::run_with_timeout;

fn compose_file(dest: &Path) -> PathBuf {
    dest.join("docker-compose.yml")
}

fn ensure_installed(dest: &Path) -> Result<()> {
    if !compose_file(dest).is_file() {
        bail!(
            "no rekono source found at {} (no docker-compose.yml there). Run `rekono install` first.",
            dest.display()
        );
    }
    Ok(())
}

/// `docker compose up -d --scale executions-worker=<workers>`, run with `dest` as the
/// working directory so the compose file's relative mounts (./config.yaml, ./docker/nginx)
/// resolve correctly.
pub fn up(dest: &Path, workers: u32, timeout: Duration) -> Result<()> {
    ensure_installed(dest)?;
    let mut cmd = Command::new("docker");
    cmd.args([
        "compose",
        "up",
        "-d",
        "--scale",
        &format!("executions-worker={workers}"),
    ])
    .current_dir(dest);
    run_with_timeout(&mut cmd, timeout, "building/starting the rekono stack")
}

/// `docker compose stop` halts containers without removing them or their volumes.
pub fn down(dest: &Path, timeout: Duration) -> Result<()> {
    ensure_installed(dest)?;
    let mut cmd = Command::new("docker");
    cmd.args(["compose", "stop"]).current_dir(dest);
    run_with_timeout(&mut cmd, timeout, "stopping the rekono stack")
}

/// `docker compose ps`, with output streamed straight to the terminal.
pub fn status(dest: &Path) -> Result<()> {
    ensure_installed(dest)?;
    let status = Command::new("docker")
        .args(["compose", "ps"])
        .current_dir(dest)
        .status()
        .context("failed to run `docker compose ps`")?;
    if !status.success() {
        bail!("`docker compose ps` exited with {status}");
    }
    Ok(())
}

/// `docker compose logs -f [service]`. Intentionally has no timeout: following logs
/// is expected to block until the user interrupts it (Ctrl+C).
pub fn logs(dest: &Path, service: Option<&str>) -> Result<()> {
    ensure_installed(dest)?;
    let mut cmd = Command::new("docker");
    cmd.args(["compose", "logs", "-f"]).current_dir(dest);
    if let Some(service) = service {
        cmd.arg(service);
    }
    let status = cmd
        .status()
        .context("failed to run `docker compose logs -f`")?;
    if !status.success() {
        bail!("`docker compose logs` exited with {status}");
    }
    Ok(())
}

/// Tear the stack down (`docker compose down`, `-v` if `purge`) and delete the cloned
/// source. `purge` also removes the postgres/nginx/wordlists volumes, which is irreversible.
pub fn uninstall(dest: &Path, purge: bool, timeout: Duration) -> Result<()> {
    if compose_file(dest).is_file() {
        let mut cmd = Command::new("docker");
        cmd.args(["compose", "down"]).current_dir(dest);
        if purge {
            cmd.arg("-v");
        }
        run_with_timeout(&mut cmd, timeout, "tearing down the rekono stack")?;
    }
    if dest.exists() {
        std::fs::remove_dir_all(dest)
            .with_context(|| format!("failed to remove {}", dest.display()))?;
    }
    Ok(())
}
