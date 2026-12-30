use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use log::debug;
use wait_timeout::ChildExt;

/// Run `cmd` to completion, killing it and returning an error if it exceeds `timeout`.
/// stdio is inherited so the caller sees live output (git clone / image pull progress).
pub fn run_with_timeout(cmd: &mut Command, timeout: Duration, what: &str) -> Result<()> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    debug!("running `{program}` ({what}), timeout={timeout:?}");

    let mut child = cmd
        .spawn()
        .with_context(|| format!("failed to spawn `{program}` while {what}"))?;

    match child
        .wait_timeout(timeout)
        .with_context(|| format!("failed waiting on `{program}` while {what}"))?
    {
        Some(status) if status.success() => Ok(()),
        Some(status) => bail!("`{program}` exited with {status} while {what}"),
        None => {
            // Still running: kill it so we don't leak a background process, then report.
            let _ = child.kill();
            let _ = child.wait();
            bail!(
                "`{program}` timed out after {timeout:?} while {what} \
                 (pass --timeout to allow more time, e.g. for a slow first image pull)"
            )
        }
    }
}

/// Confirm `program` is on PATH and runs, by invoking it with `version_args`.
/// Output is discarded; only the exit status matters.
pub fn ensure_available(program: &str, version_args: &[&str], hint: &str) -> Result<()> {
    let ran = Command::new(program)
        .args(version_args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match ran {
        Ok(status) if status.success() => Ok(()),
        _ => bail!("`{program}` was not found or did not run correctly. {hint}"),
    }
}
