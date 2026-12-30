# Rekono for Arch Linux and ArxOS

**Rekono-Arx** is a downstream Arch-family port and packaging integration for the official
[Rekono](https://github.com/pablosnt/rekono) security testing and pentest-automation toolkit.
It makes the upstream toolkit accessible to **ArxOS users and other Arch Linux users** through
a Rust build and the Arx community package registry.

This is a port/integration of the official Rekono project for the Arch ecosystem. It is not a
new upstream Rekono implementation, and it does not rewrite the upstream application in Rust.
The original Rekono services are fetched from a pinned upstream source revision and run using
Docker Compose. The Rust program here is the Arch/ArxOS integration layer for installing,
verifying, and managing that upstream stack.

## Why the name rekono-arx?

The **rekono-arx** repository and Cargo package name distinguish this downstream Arch/ArxOS
port from the official upstream **Rekono** repository. The suffix identifies the community
packaging and integration maintained for ArxOS and compatible Arch distributions.

The installed executable and Arx community package target are intentionally named **rekono**.
Users run the familiar command: rekono --help

## Who is it for?

- **ArxOS users** who want Rekono available through the Arx community package registry.
- **Arch Linux users** who want to build the integration from source and run the official
  Rekono stack on their system.
- Maintainers who want an auditable, commit-pinned integration rather than a moving branch.

## How it works

1. Arx builds this repository as a Rust package. The resulting executable is named rekono.
2. rekono install clones the official upstream repository and checks out the reviewed commit.
3. The launcher verifies that the checkout HEAD exactly matches the configured pin. A mismatch
   is an error; it will not silently run another source revision.
4. rekono up, status, logs, and down manage the upstream Docker Compose stack from the upstream
   checkout directory.

No Rekono application source is copied into this repository. The upstream project remains the
source of the actual toolkit.

## Build on Arch Linux or ArxOS

Install Rust/Cargo, Git, Docker Engine, and the Docker Compose plugin using your distribution's
package-management method. Ensure the Docker daemon is running before starting the stack.

    git clone https://github.com/0xb0rn3/rekono-arx.git
    cd rekono-arx
    cargo build --release --locked

The resulting executable is target/release/rekono. For a local system-wide installation:

    sudo install -Dm755 target/release/rekono /usr/local/bin/rekono

The Arx community registry target is:

    arx pub install rekono

The registry checks out the exact source commit recorded in `community.db` and runs this
repository's `install.sh`. The installer downloads the matching precompiled binary for
x86_64 or aarch64 and verifies its pinned SHA-256 before installing it. The registry's
`verify` commit must include the installer; after a registry pin update is merged and its
index is refreshed, the command above installs the published binary without requiring Cargo.
Until that pin update is available, install directly with:

    ./install.sh --user

## Precompiled binaries

Tagged releases publish ready-to-run Linux binaries on the GitHub Releases page:

[Download the latest Rekono-Arx release](https://github.com/0xb0rn3/rekono-arx/releases/latest)

Each release currently provides:
- `x86_64-unknown-linux-gnu` for 64-bit Intel/AMD Linux systems.
- `aarch64-unknown-linux-gnu` for 64-bit ARM Linux systems.

Each architecture has a standalone `rekono` executable and a `.tar.gz` archive. A combined
`SHA256SUMS` file is attached to every release so downloads can be verified:

    sha256sum -c SHA256SUMS

The binary is precompiled, but it still requires Git, Docker Engine, and the Docker Compose
plugin to clone and run the upstream Rekono services. It does not bundle the upstream application
or container images.

To publish a new binary release, push a version tag that exactly matches the Cargo package
version. For example, after setting `version = "0.1.0"` in `Cargo.toml`, create and push
`v0.1.0`. GitHub Actions builds both architectures, checks the executable starts and prints
its help, packages the binaries, generates SHA-256 checksums, and publishes a GitHub Release.
The pipeline does not publish automatically from unreviewed upstream sync PRs.


    rekono install              # clone upstream and verify the pinned commit
    rekono up                   # start the stack (default: 5 execution workers)
    rekono up --workers 3       # choose a different worker replica count
    rekono status               # show Compose service status
    rekono logs                 # follow logs for all services
    rekono logs backend         # follow one service
    rekono down                 # stop containers but retain persistent data
    rekono verify               # verify the local upstream checkout still matches the pin
    rekono uninstall            # stop the stack and remove the upstream checkout
    rekono uninstall --purge    # also remove Docker volumes (DESTROYS persisted stack data)

Global options include --dest (alternate upstream checkout directory), --timeout
(subprocess timeout in seconds), and --verbose. Run rekono COMMAND --help for details.

The default upstream checkout location is $XDG_DATA_HOME/rekono-arx/rekono, or
~/.local/share/rekono-arx/rekono when XDG_DATA_HOME is not set.

## Requirements

- Arch Linux, ArxOS, or another compatible Arch-family environment.
- Git.
- Docker Engine and the Docker Compose plugin (docker compose version).
- A running Docker daemon.
- Rust/Cargo for manual source builds. Arx builds the registered source package itself.

The first start downloads the container images referenced by the upstream Compose configuration.
Allow sufficient disk space and time for the initial image pulls.

## Upstream source pin

This integration currently tracks the reviewed **Rekono 2.0.1** source revision:

| Field | Value |
|---|---|
| Official upstream | https://github.com/pablosnt/rekono |
| Upstream tag | 2.0.1 |
| Pinned commit | a6a4180236cc3ecd9a446906163aec304c3600d0 |

The install command checks out this exact commit and verifies the resulting HEAD. Do not replace
the pin with a branch name or a moving tag.

### Automatic upstream release checks

GitHub Actions checks the official Rekono repository for a newer published stable release every
six hours, and can also be run manually from the Actions tab. When a newer release appears, the
workflow resolves its tag to a full commit SHA, updates the source pin and this README, and opens
or refreshes a pull request in this repository.

Updates are **reviewed before merging**. The workflow does not silently change the pinned source,
auto-merge upstream changes, or deploy a new version without review. The normal Rust CI must pass
on the update pull request. This keeps ArxOS/Arch users on a reproducible revision while still
notifying maintainers promptly when official Rekono releases land.

After merging an upstream update, the verify SHA in the Arx community registry must also be
updated to the new HEAD commit of this repository. That registry contribution is a separate PR
to arx-pub-db.

### Container image pinning limitation

The upstream Compose file at the currently pinned revision references container images by mutable
tags (including latest) rather than immutable image digests. The source commit pin therefore
verifies the launcher and Compose configuration, but it does not make the downloaded images
immutable. Review upstream image provenance before deploying the stack. Digest-pinning those
images is a separate supply-chain hardening task.

## Registry contribution and trust

The intended Arx community entry is named rekono and points to this repository. Community
entries are maintained independently and are not official, vetted, or signed by ArxOS unless the
registry explicitly states otherwise. Review the source before installing it.

## Licensing and attribution

This repository's Rust integration code is MIT licensed (see LICENSE). The upstream Rekono
application is separately licensed under GPL-3.0 by its upstream author, Pablo Santiago López.
This repository does not vendor or relicense the upstream application; it fetches the pinned
upstream source at install time. Respect the upstream project's license and notices when using
or redistributing the toolkit.
