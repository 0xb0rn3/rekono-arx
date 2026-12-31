# Rekono for Arch Linux and ArxOS

**rekono-arx** is the native Arch Linux and ArxOS packaging port of the official
[Rekono](https://github.com/pablosnt/rekono) security assessment platform. The installed package
and command are named **rekono**.

This port follows the native deployment introduced by Kali's Rekono 2.0.0 package. It builds the
official backend, Nuxt frontend and email templates from a pinned upstream commit, then installs
a systemd-managed application stack. It does **not** use Docker Compose for a clean install.

## Why the name rekono-arx?

The repository name distinguishes this Arch/ArxOS packaging work from the official upstream
Rekono project. The package and executable keep the short upstream name, so users launch it with
the rekono command.

## Install

### ArxOS

Install through the Arx community registry:

    arx pub install rekono

The registry uses this repository's root installer. In root mode, it provisions the declared
runtime and build packages with pacman, creates a temporary unprivileged build account, builds the
pinned application package, installs it and applies the systemd user/runtime configuration. The
temporary builder account is removed at the end. Users do not separately install Docker, Compose,
PostgreSQL, Valkey, Node.js, Nginx or the Python runtime.

### Arch Linux

Install the Arch build tools once, then build and install this repository:

    sudo pacman -S --needed base-devel git
    git clone https://github.com/0xb0rn3/rekono-arx.git
    cd rekono-arx
    ./install.sh

The helper runs makepkg as the current user. makepkg installs the declared dependencies through
pacman and builds the native application package. Do not run makepkg as root.

The package uses the same PKGBUILD planned for an AUR submission. .SRCINFO is committed and
checked against makepkg --printsrcinfo in the Arch CI job.

## Start and manage Rekono

The stack is intentionally not enabled at boot. Run:

    rekono

or:

    rekono start

The first start initializes the private PostgreSQL cluster, creates the Valkey queue, builds the
locked Python environment, applies database migrations, updates Rekono tool metadata and starts
the frontend, API, workers and local reverse proxy. The first initialization needs an internet
connection to fetch the locked Python runtime/dependencies and may take several minutes.

The local interface is:

    https://127.0.0.1:26443

The first administrator account is created with a unique randomly generated password. Its
credentials are written to:

    /var/lib/rekono/initial-admin.txt

That file is owned by the rekono service user and has mode 0600; read it with administrator
privileges, sign in, change the password, then remove the file.

Available commands:

    rekono start          # start the app and wait for services to be ready
    rekono start --open   # start and open the local web interface
    rekono stop           # stop services without deleting the database
    rekono restart        # restart the complete service group
    rekono status         # show the systemd target state
    rekono logs           # follow Rekono systemd logs
    rekono doctor         # check installed runtime components
    rekono version        # show package and upstream versions
    rekono --help

## Native service layout

The Arch package declares and installs the runtime stack through pacman:

- PostgreSQL 18 or newer, using a separate Rekono data directory at /var/lib/rekono/postgresql.
- Valkey, bound to loopback on its own queue port.
- Node.js running the prebuilt Nuxt frontend.
- Python backend and queue workers using the upstream locked uv environment.
- Nginx reverse proxy and a local self-signed TLS certificate.
- systemd target and service units with a dedicated rekono user/group and service write-path restrictions.

The Rekono PostgreSQL cluster is private to this application. It does not replace or reconfigure a
system-wide PostgreSQL cluster. Before applying upstream database migrations, the initializer
creates a private custom-format `pg_dump` snapshot under `/var/lib/rekono/backups` and retains the
five newest successful snapshots. If the backup fails, migrations are stopped. Stopping or
uninstalling the package does not automatically delete scan results, backups or the database directory.

This Arch port currently provisions a fresh Rekono 2.x database; it does **not** automatically
import Rekono 1.x Docker volumes or PostgreSQL 14 data. Do not point the new PostgreSQL 18 service
at an old data directory. Rekono upstream documents known data-model losses in the 1.x-to-2.x
migration; back up the old installation separately and follow the official upgrade guide before
attempting any migration: https://github.com/pablosnt/rekono/blob/main/UPGRADE.md.

Optional scanners and wordlists are declared as optional package dependencies. The Docker package
is optional and is only relevant when importing data from legacy Rekono 1.x Docker installations;
it is not part of a clean Rekono 2.x deployment.

## Build from source

To build the same installable Arch package manually:

    makepkg --syncdeps --cleanbuild

The package build fetches the exact upstream commit declared in PKGBUILD, verifies the checked
out commit, builds the frontend and email templates using the upstream-pinned pnpm version, then
builds the Rust service manager with the committed Cargo lockfile. makepkg --install installs
the resulting package and its dependencies.

A plain Cargo build produces only the small systemd manager, not the Rekono application stack:

    cargo build --release --locked

The complete application is delivered by the Arch package build.

## Upstream source pin and updates

| Field | Value |
|---|---|
| Official upstream | https://github.com/pablosnt/rekono |
| Upstream version | 2.0.1 |
| Pinned commit | a6a4180236cc3ecd9a446906163aec304c3600d0 |

The package tracks immutable upstream commits, not a moving branch at install time. Its automatic
updater checks every six hours for a newer signed stable release and for verified commits on the
official upstream main branch. Upstream's contribution policy reserves main for released hotfixes;
new feature work on develop is left out until an official stable release.

When a change is found, the updater opens or refreshes a review PR, updates PKGBUILD, .SRCINFO and
the recorded upstream pin, and dispatches the clean-Arch build/integration workflow for that PR.
It never auto-merges or upgrades a running installation. After a reviewed package update is
merged, users receive it through the normal Arch package manager update flow (for example pacman
or their AUR helper).

## Tests and release status

GitHub Actions runs Rust tests and builds the package inside a disposable Arch Linux container
with systemd as PID 1. The integration job runs the one-command installer, which installs
dependencies and builds the package, then executes the installed rekono binary, starts the real
service target, checks the HTTPS frontend and backend API, checks the initial credential file
permissions, and stops the services.

A successful Rust-only build is not treated as a successful application release. The native
package is ready for distribution only when the Arch integration job passes.

## Security and licensing

Rekono is an active security assessment tool. Only scan systems and targets for which you have
explicit authorization. The default web interface listens on loopback and is not exposed to the
network by default.

The Rekono application is licensed under GNU GPL version 3. The small Rekono-Arx service manager
is MIT licensed. The upstream license is installed with the application package.
