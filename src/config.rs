use std::env;
use std::path::PathBuf;

use anyhow::{anyhow, Result};

/// Upstream source this wrapper builds and launches.
pub const REKONO_REPO_URL: &str = "https://github.com/pablosnt/rekono";

/// Upstream release tag that was reviewed before pinning the commit below.
/// Bump this (and REKONO_PINNED_COMMIT, and the `verify` field in arx-pub-db's
/// community.db) only after re-reviewing the new tag's diff.
pub const REKONO_PINNED_TAG: &str = "2.0.1";

/// Full 40-hex commit that REKONO_PINNED_TAG resolves to on the upstream repo.
/// This is the "verify" pin required by arx-pub-db: install refuses to proceed
/// if the clone doesn't land here exactly.
pub const REKONO_PINNED_COMMIT: &str = "a6a4180236cc3ecd9a446906163aec304c3600d0";

/// Where the pinned rekono source is cloned to by default: $XDG_DATA_HOME/rekono-arx/rekono,
/// falling back to ~/.local/share/rekono-arx/rekono.
pub fn default_install_dir() -> Result<PathBuf> {
    let base = if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        PathBuf::from(xdg)
    } else {
        let home = env::var("HOME").map_err(|_| {
            anyhow!("could not determine a data directory: set $HOME or $XDG_DATA_HOME")
        })?;
        PathBuf::from(home).join(".local").join("share")
    };
    Ok(base.join("rekono-arx").join("rekono"))
}
