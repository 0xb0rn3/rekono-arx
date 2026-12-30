#!/usr/bin/env bash
# Install the reviewed, precompiled Rekono-Arx launcher.
# The release version and per-architecture SHA-256 values are pinned in this script.
set -Eeuo pipefail

VERSION="0.1.0"
BASE_URL="https://github.com/0xb0rn3/rekono-arx/releases/download/v${VERSION}"

usage() {
  cat <<'USAGE'
Usage: ./install.sh [--user | --system]

  --user    Install to ~/.local/bin/rekono (no privilege escalation).
  --system  Install to /usr/local/bin/rekono (uses sudo when needed).
  --help    Show this help.

With no option, regular users get a user-local install and root gets a system install.
USAGE
}

MODE="auto"
while (($#)); do
  case "$1" in
    --user) MODE="user" ;;
    --system) MODE="system" ;;
    --help|-h) usage; exit 0 ;;
    *) echo "rekono: unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

case "$(uname -m)" in
  x86_64)
    ASSET="rekono-${VERSION}-x86_64-unknown-linux-gnu"
    SHA256="aba0109d37369bd7f5761131dd4577e256ff3c427bfb254b296a011b61da107e"
    ;;
  aarch64|arm64)
    ASSET="rekono-${VERSION}-aarch64-unknown-linux-gnu"
    SHA256="c4acc8eb84cde9dc93e0da96ccabe01bd7826833b4baf2355f78e0ef4b31fc6f"
    ;;
  *)
    echo "rekono: no precompiled v${VERSION} binary for architecture $(uname -m)." >&2
    echo "Supported architectures: x86_64 and aarch64." >&2
    exit 1
    ;;
esac

for tool in curl sha256sum install; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "rekono: required installer utility '$tool' is missing." >&2
    exit 1
  }
done

if [[ "$MODE" == "auto" ]]; then
  if [[ "$(id -u)" -eq 0 ]]; then MODE="system"; else MODE="user"; fi
fi

case "$MODE" in
  user)
    [[ -n "${HOME:-}" && "$HOME" != "/" ]] || {
      echo "rekono: HOME is not set to a usable user directory." >&2
      exit 1
    }
    DEST="$HOME/.local/bin/rekono"
    ;;
  system)
    DEST="/usr/local/bin/rekono"
    if [[ "$(id -u)" -ne 0 ]]; then
      command -v sudo >/dev/null 2>&1 || {
        echo "rekono: system install requires sudo or root." >&2
        exit 1
      }
      sudo -v
    fi
    ;;
esac

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
BINARY="$TMP_DIR/rekono"

echo "rekono: downloading v${VERSION} for $(uname -m)"
curl --fail --silent --show-error --location \
  --proto '=https' --tlsv1.2 --retry 3 --retry-all-errors \
  --output "$BINARY" "${BASE_URL}/${ASSET}"

echo "rekono: verifying pinned SHA-256"
printf '%s  %s\n' "$SHA256" "$BINARY" | sha256sum --check --status || {
  echo "rekono: checksum mismatch; refusing to install." >&2
  exit 1
}

chmod 755 "$BINARY"
"$BINARY" --help >/dev/null

if [[ "$MODE" == "system" && "$(id -u)" -ne 0 ]]; then
  sudo install -Dm755 "$BINARY" "$DEST"
else
  install -Dm755 "$BINARY" "$DEST"
fi

echo "rekono: installed to $DEST"
for dependency in git docker; do
  if ! command -v "$dependency" >/dev/null 2>&1; then
    echo "rekono: note: '$dependency' is required at runtime but was not found." >&2
  fi
done
if command -v docker >/dev/null 2>&1 && ! docker compose version >/dev/null 2>&1; then
  echo "rekono: note: the Docker Compose plugin ('docker compose') is required at runtime." >&2
fi
if [[ "$MODE" == "user" ]]; then
  case ":$PATH:" in
    *":$HOME/.local/bin:"*) ;;
    *) echo "Add ~/.local/bin to PATH to run 'rekono' from any directory." ;;
  esac
fi
echo "Run 'rekono --help' to get started."
