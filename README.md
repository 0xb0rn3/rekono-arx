# Rekono for Arch Linux and ArxOS

[![Rekono-Arx CI](https://github.com/0xb0rn3/rekono-arx/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/0xb0rn3/rekono-arx/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/0xb0rn3/rekono-arx)](https://github.com/0xb0rn3/rekono-arx/releases/latest)

**rekono-arx** is the native Arch Linux and ArxOS packaging port of the official
[Rekono](https://github.com/pablosnt/rekono) security assessment platform. The installed Arch
package and command are named **rekono**.

The port builds the official Rekono backend, Nuxt frontend and email templates from an immutable
upstream source pin, then installs a systemd-managed application stack. A clean installation does
not require Docker Compose.

## Install

### ArxOS — community registry

Once the Rekono entry is available in the ArxOS community registry, install it with:

```sh
arx pub install rekono
```

The community installer clones this repository at its reviewed, pinned revision and runs the root
installer. It provisions the declared dependencies with pacman, creates a temporary unprivileged
build account, builds the Arch package, installs it through pacman, and removes the temporary
builder account. It does not require a separate Docker or Compose installation.

Community registry entries are community-contributed and are not official, vetted or signed by
Stingray Labs. Review the source and install at your own discretion.

### Arch Linux — build from source

```sh
sudo pacman -S --needed base-devel git
git clone https://github.com/0xb0rn3/rekono-arx.git
cd rekono-arx
./install.sh
```

The helper runs `makepkg` as the current user. Do not run `makepkg` as root. The resulting package
is installed through pacman with its declared runtime dependencies.

### Download a prebuilt release

The latest release is **[Rekono-Arx v0.2.0](https://github.com/0xb0rn3/rekono-arx/releases/tag/v0.2.0)**.

| Asset | Architecture | What it contains |
|---|---|---|
| [Arch package](https://github.com/0xb0rn3/rekono-arx/releases/download/v0.2.0/rekono-2.0.1-1-x86_64.pkg.tar.zst) | x86_64 | Complete Rekono 2.0.1 application, native service manager and systemd units |
| [Manager binary](https://github.com/0xb0rn3/rekono-arx/releases/download/v0.2.0/rekono-0.2.0-x86_64-unknown-linux-gnu) | x86_64 | Standalone Rust service manager only |
| [Manager binary](https://github.com/0xb0rn3/rekono-arx/releases/download/v0.2.0/rekono-0.2.0-aarch64-unknown-linux-gnu) | AArch64 | Standalone Rust service manager only |
| [SHA256SUMS](https://github.com/0xb0rn3/rekono-arx/releases/download/v0.2.0/SHA256SUMS) | All assets | SHA-256 checksums for release downloads |

The **complete application package is validated for x86_64**. The AArch64 manager binary is built
and tested on a native ARM64 runner, but it does not bundle the backend, frontend, PostgreSQL,
Valkey or service units. A full Arch Linux ARM application-package integration test is not yet
published, so do not treat the ARM64 manager download as a complete ARM64 application package.

To verify downloaded release files, place the downloaded assets and `SHA256SUMS` in the same
directory and run:

```sh
sha256sum -c SHA256SUMS
```

## Start and manage Rekono

The systemd target is intentionally not enabled at boot. Start Rekono when you need it:

```sh
rekono
# or
rekono start
```

The first start initializes the private PostgreSQL cluster, creates the Valkey queue, builds the
locked Python environment, applies database migrations, updates Rekono tool metadata and starts
the frontend, API, workers and local reverse proxy. The first initialization needs an internet
connection and can take several minutes.

The local interface is:

```
https://127.0.0.1:26443
```

The first administrator account receives a unique randomly generated password. Its credentials
are written to `/var/lib/rekono/initial-admin.txt`, owned by the `rekono` service user with mode
`0600`. Read it with administrator privileges, sign in, change the password, then remove the file.

Available commands:

| Command | Purpose |
|---|---|
| `rekono start` | Start the full stack and wait for service readiness |
| `rekono start --open` | Start the stack and open the local interface |
| `rekono stop` | Stop services without deleting the database |
| `rekono restart` | Restart the complete service group |
| `rekono status` | Show the systemd target state |
| `rekono logs` | Follow Rekono systemd logs |
| `rekono doctor` | Check installed runtime components |
| `rekono version` | Show manager/package and upstream versions |
| `rekono --help` | Show command help |

## Native service layout

The Arch package installs and manages an isolated application stack:

- PostgreSQL 18 or newer, with a dedicated data directory at `/var/lib/rekono/postgresql`.
- Valkey, bound to loopback on its own queue port.
- Node.js running the prebuilt Nuxt frontend.
- Python backend and queue workers using the upstream locked `uv` environment.
- Nginx reverse proxy and a local self-signed TLS certificate.
- systemd target and service units with a dedicated `rekono` user/group and restricted writable paths.

The Rekono PostgreSQL cluster is private to this application. It does not replace or reconfigure a
system-wide PostgreSQL cluster. Before applying upstream database migrations, the initializer
creates a private custom-format `pg_dump` snapshot under `/var/lib/rekono/backups` and retains the
five newest successful snapshots. If the backup fails, migrations are stopped. Stopping or
uninstalling the package does not automatically delete scan results, backups or the database
directory.

This port provisions a fresh Rekono 2.x database. It does **not** automatically import Rekono 1.x
Docker volumes or PostgreSQL 14 data. Do not point the new PostgreSQL 18 service at an old data
directory. Rekono upstream documents data-model losses in the 1.x-to-2.x migration; back up the old
installation separately and follow the [official upgrade guide](https://github.com/pablosnt/rekono/blob/main/UPGRADE.md)
before attempting a migration.

Optional scanners and wordlists are declared as optional package dependencies. Docker is optional
and only relevant to legacy Rekono 1.x data-import workflows; it is not part of a clean Rekono 2.x
deployment.

## Versions and upstream updates

These version numbers refer to different components:

| Component | Version |
|---|---|
| Rekono-Arx Rust manager / GitHub release | `0.2.0` |
| Official Rekono application source | `2.0.1` |
| Arch package release | `2.0.1-1` |

The package builds from the immutable upstream Rekono commit recorded in `PKGBUILD` and
`packaging/UPSTREAM_VERSION`. It does not build from a moving branch during installation.

The GitHub updater checks every six hours for newer signed stable releases and verified commits on
the official upstream `main` branch. Upstream's contribution policy reserves `main` for released
hotfixes; new feature work on `develop` is not pulled into the package until upstream publishes a
stable release.

When a qualifying change is found, automation opens or refreshes a review PR, updates `PKGBUILD`,
`.SRCINFO` and the recorded upstream pin, then dispatches clean-Arch validation. It never auto-merges
an update or upgrades a running installation. After a reviewed package update is merged, users
receive it through their normal Arch package-manager update flow.

## Build and release validation

[View GitHub Actions](https://github.com/0xb0rn3/rekono-arx/actions).

The CI pipeline checks Rust formatting/tests, builds the manager, validates the package metadata,
and builds/installs the application package inside a disposable Arch Linux systemd environment.
The full integration test performs first-start initialization, verifies the HTTPS frontend and
backend API, checks the initial-admin and migration-backup file permissions, and stops the services
cleanly.

The `v0.2.0` release completed all required gates:

- Native x86_64 manager tests and build.
- Native AArch64 manager tests and build on an ARM64 runner.
- Complete x86_64 Arch package build and installation.
- First-start database initialization and pre-migration backup checks.
- HTTPS frontend and backend API health checks.
- Secure `0600` permissions for the initial administrator credentials and migration backup.
- Clean service shutdown and release asset publication.

The AArch64 manager validation does not imply that the full Rekono application package is
available or validated for ARM64.

## Security and licensing

Rekono is a security assessment platform. Only scan systems and targets for which you have explicit
authorization. The default web interface binds to loopback and is not exposed to the network by
default.

The Rekono application is licensed under GNU GPL version 3. The small Rekono-Arx service manager
is MIT licensed. Both licenses are installed with the package.
