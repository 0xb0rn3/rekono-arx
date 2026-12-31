# Maintainer: 0xb0rn3 <contact@oxborn3.com>
# Native Arch package based on Kali's current native Rekono deployment.
pkgname=rekono
pkgver=2.0.1
pkgrel=1
pkgdesc="Native offensive-security automation platform (Arch/ArxOS port)"
arch=('x86_64' 'aarch64')
url="https://github.com/pablosnt/rekono"
license=('GPL-3.0-only' 'MIT')
depends=(
  'curl'
  'file'
  'iproute2'
  'nginx'
  'nodejs'
  'openssl'
  'postgresql>=18'
  'sudo'
  'uv'
  'valkey'
  'xdg-utils'
)
makedepends=('cargo' 'git' 'npm')
optdepends=(
  'nmap: network discovery and port scanning'
  'nuclei: template-based vulnerability scanning'
  'gobuster: directory and DNS enumeration'
  'nikto: web server scanning'
  'seclists: security testing wordlists'
  'metasploit: exploitation framework integration'
  'zaproxy: web application security testing'
  'docker: import legacy Rekono 1.x Docker data only'
)
backup=('etc/rekono/config.yaml' 'etc/rekono/nginx.conf' 'etc/rekono/postgresql.conf' 'etc/rekono/valkey.conf' 'etc/rekono/rekono.conf')
options=('!strip')
_upstream_commit='a6a4180236cc3ecd9a446906163aec304c3600d0'
_pnpm_version='12.21.0'
source=(
  "rekono-upstream::git+https://github.com/pablosnt/rekono.git#commit=${_upstream_commit}"
)
sha256sums=('SKIP')

prepare() {
  local actual
  actual="$(git -C "$srcdir/rekono-upstream" rev-parse HEAD)"
  [[ "$actual" == "$_upstream_commit" ]] || {
    error "Upstream source pin mismatch: expected $_upstream_commit, got $actual"
    return 1
  }
}

build() {
  export CI=true
  export NODE_OPTIONS="--max-old-space-size=4096"
  export CARGO_TARGET_DIR="$srcdir/cargo-target"

  mkdir -p "$srcdir/build-tools"
  npm install --prefix "$srcdir/build-tools" --no-save --no-audit --no-fund "pnpm@$_pnpm_version"
  local pnpm="$srcdir/build-tools/node_modules/.bin/pnpm"

  msg2 "Building Rekono frontend from pinned upstream source"
  (cd "$srcdir/rekono-upstream/frontend"
    "$pnpm" install --frozen-lockfile --prod --ignore-scripts
    "$pnpm" run build
  )

  msg2 "Building Rekono email templates"
  (cd "$srcdir/rekono-upstream/email-templates"
    "$pnpm" install --frozen-lockfile --prod --ignore-scripts
    "$pnpm" run build
  )

  msg2 "Building the native rekono service manager"
  cargo build --release --locked --manifest-path "$startdir/Cargo.toml"
}

check() {
  export CARGO_TARGET_DIR="$srcdir/cargo-target"
  cargo test --locked --manifest-path "$startdir/Cargo.toml"
  "$CARGO_TARGET_DIR/release/rekono" --help >/dev/null
  "$CARGO_TARGET_DIR/release/rekono" --version >/dev/null
  [[ -s "$srcdir/rekono-upstream/frontend/.output/server/index.mjs" ]]
}

package() {
  local upstream="$srcdir/rekono-upstream"
  local share="$pkgdir/usr/share/rekono"
  install -Dm755 "$srcdir/cargo-target/release/rekono" "$pkgdir/usr/bin/rekono"

  install -d "$share/backend" "$share/frontend"
  cp -a "$upstream/backend/." "$share/backend/"
  rm -rf "$share/backend/tests" "$share/backend/.venv"
  cp -a "$upstream/frontend/.output/." "$share/frontend/"
  install -Dm644 "$upstream/LICENSE.txt" "$pkgdir/usr/share/licenses/rekono/UPSTREAM-LICENSE"
  install -Dm644 "$startdir/LICENSE" "$pkgdir/usr/share/licenses/rekono/REKONO-ARX-LICENSE"
  install -Dm644 "$startdir/packaging/UPSTREAM_VERSION" "$share/UPSTREAM_VERSION"

  install -Dm644 "$startdir/packaging/config.yaml" "$share/config.yaml"
  install -Dm644 "$startdir/packaging/config.yaml" "$pkgdir/etc/rekono/config.yaml"
  install -Dm644 "$startdir/packaging/rekono.conf" "$pkgdir/etc/rekono/rekono.conf"
  install -Dm644 "$startdir/packaging/nginx.conf" "$pkgdir/etc/rekono/nginx.conf"
  install -Dm644 "$startdir/packaging/postgresql.conf" "$pkgdir/etc/rekono/postgresql.conf"
  install -Dm644 "$startdir/packaging/valkey.conf" "$pkgdir/etc/rekono/valkey.conf"

  install -d "$pkgdir/usr/lib/rekono"
  install -m755 "$startdir/packaging/libexec/"* "$pkgdir/usr/lib/rekono/"
  install -Dm644 "$startdir/packaging/systemd/rekono.target" "$pkgdir/usr/lib/systemd/system/rekono.target"
  for unit in "$startdir"/packaging/systemd/*.service; do
    install -Dm644 "$unit" "$pkgdir/usr/lib/systemd/system/${unit##*/}"
  done
  install -Dm644 "$startdir/packaging/systemd/executions-capabilities.conf" "$pkgdir/usr/lib/systemd/system/rekono-worker@executions.service.d/capabilities.conf"
  install -Dm644 "$startdir/packaging/sysusers.conf" "$pkgdir/usr/lib/sysusers.d/rekono.conf"
  install -Dm644 "$startdir/packaging/tmpfiles.conf" "$pkgdir/usr/lib/tmpfiles.d/rekono.conf"
}

# The target is intentionally not enabled at boot. Users start Rekono on demand.
