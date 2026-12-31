#!/usr/bin/env bash
# One-command installer for ArxOS and manual Arch source builds.
# Root mode provisions declared dependencies, builds as a temporary unprivileged account,
# then installs the generated package through pacman.
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "$(readlink -f -- "$0")")" && pwd)"

if (( EUID == 0 )); then
  command -v pacman >/dev/null 2>&1 || {
    echo "This installer requires Arch Linux or an Arch-based system with pacman." >&2
    exit 1
  }

  pacman -S --needed --noconfirm \
    base-devel cargo git npm sudo \
    curl file iproute2 nginx nodejs openssl postgresql valkey uv xdg-utils

  BUILD_ROOT="$(mktemp -d /var/tmp/rekono-build.XXXXXX)"
  BUILD_HOME="$(mktemp -d /var/tmp/rekono-builder-home.XXXXXX)"
  BUILD_USER="rekono-builder-$$"
  cleanup() {
    userdel --remove "$BUILD_USER" >/dev/null 2>&1 || true
    rm -rf -- "$BUILD_ROOT" "$BUILD_HOME"
  }
  trap cleanup EXIT

  useradd --system --no-create-home --home-dir "$BUILD_HOME" --shell /usr/bin/nologin "$BUILD_USER"
  cp -a "$SCRIPT_DIR/." "$BUILD_ROOT/"
  chown -R "$BUILD_USER:$BUILD_USER" "$BUILD_ROOT" "$BUILD_HOME"

  echo "Building the pinned Rekono source as an unprivileged temporary user."
  runuser -u "$BUILD_USER" -- env HOME="$BUILD_HOME" CARGO_HOME="$BUILD_HOME/.cargo" \
    bash -lc "cd '$BUILD_ROOT' && makepkg --nodeps --cleanbuild --noconfirm"

  package="$(find "$BUILD_ROOT" -maxdepth 1 -type f -name 'rekono-*.pkg.tar.zst' -print -quit)"
  test -n "$package" || {
    echo "makepkg completed without producing a Rekono package." >&2
    exit 1
  }

  artifact_dir="$(printenv REKONO_ARTIFACT_DIR 2>/dev/null || true)"
  if [[ -n "$artifact_dir" ]]; then
    install -Dm644 "$package" "$artifact_dir/$(basename "$package")"
  fi
  pacman -U --noconfirm "$package"
  systemd-sysusers /usr/lib/sysusers.d/rekono.conf
  systemd-tmpfiles --create /usr/lib/tmpfiles.d/rekono.conf
  systemctl daemon-reload
  echo "Rekono was installed. Start it with: rekono"
  echo "Local web interface: https://127.0.0.1:26443"
else
  command -v makepkg >/dev/null 2>&1 || {
    echo "makepkg is missing. Install the Arch base-devel group first." >&2
    exit 1
  }
  exec makepkg --syncdeps --install --cleanbuild --noconfirm
fi
