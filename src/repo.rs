use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use log::info;

use crate::util::run_with_timeout;

/// Clone `url` into `dest` and check out `commit` exactly, verifying the result.
/// Refuses to run if `dest` already exists, so a stale or tampered checkout is
/// never silently reused.
pub fn clone_and_pin(url: &str, commit: &str, dest: &Path, timeout: Duration) -> Result<()> {
    if dest.exists() {
        bail!(
            "destination `{}` already exists; run `rekono uninstall` first, \
             or pass --dest to install somewhere else",
            dest.display()
        );
    }
    let parent = dest
        .parent()
        .context("destination path has no parent directory")?;
    std::fs::create_dir_all(parent)
        .with_context(|| format!("failed to create `{}`", parent.display()))?;

    let dest_str = dest
        .to_str()
        .context("destination path is not valid UTF-8")?;

    info!("cloning {url} into {}", dest.display());
    let mut clone_cmd = Command::new("git");
    clone_cmd.args(["clone", "--no-tags", url, dest_str]);
    run_with_timeout(&mut clone_cmd, timeout, "cloning rekono")?;

    info!("checking out pinned commit {commit}");
    let mut checkout_cmd = Command::new("git");
    checkout_cmd
        .args(["checkout", "--detach", commit])
        .current_dir(dest);
    run_with_timeout(&mut checkout_cmd, timeout, "checking out the pinned commit")?;

    verify_pinned(dest, commit)
}

/// Confirm `dest`'s checked-out HEAD is exactly `commit`. Fails closed: any
/// mismatch (wrong commit, missing repo, corrupted clone) is an error, never
/// a warning, since this is the one guarantee arx-pub-db's "verify" pin gives.
pub fn verify_pinned(dest: &Path, commit: &str) -> Result<()> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(dest)
        .output()
        .with_context(|| format!("failed to run `git rev-parse HEAD` in {}", dest.display()))?;

    if !output.status.success() {
        bail!(
            "`git rev-parse HEAD` failed in {} (is this a git checkout? run `rekono install`)",
            dest.display()
        );
    }

    let head = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !head.eq_ignore_ascii_case(commit) {
        bail!(
            "source at {} is on commit {head}, not the pinned {commit}. \
             Refusing to continue: the clone may be stale, tampered with, \
             or installed with an overridden --commit.",
            dest.display()
        );
    }

    info!("verified source is pinned to {commit}");
    Ok(())
}
