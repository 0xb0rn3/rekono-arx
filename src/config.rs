use std::env;
use std::path::PathBuf;

use anyhow::{anyhow, Result};

/// Official upstream source this Arch/ArxOS integration builds and launches.
pub const REKONO_REPO_URL: &str = "https://github.com/pablosnt/rekono";

/// Latest upstream release revision reviewed for this packaging integration.
/// Update only through the upstream-release review workflow.
pub const REKONO_PINNED_TAG: &str = "2.0.1";

/// Full immutable upstream commit for REKONO_PINNED_TAG.
/// Install refuses to continue if the checked-out HEAD does not match.
pub const REKONO_PINNED_COMMIT: &str = "a6a4180236cc3ecd9a446906163aec304c3600d0";

/// Where the pinned upstream source is cloned to by default: $XDG_DATA_HOME/rekono-arx/rekono,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_pin_is_a_full_commit_sha() {
        assert_eq!(REKONO_PINNED_COMMIT.len(), 40);
        assert!(REKONO_PINNED_COMMIT.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn upstream_source_is_https() {
        assert!(REKONO_REPO_URL.starts_with("https://"));
    }
}
