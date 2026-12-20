#!/usr/bin/env bash
# PDFtoMD starten (Linux / macOS). Baut beim ersten Aufruf automatisch.
#   ./start.sh            starten
#   ./start.sh --rebuild  neu bauen und starten
set -e
cd "$(dirname "${BASH_SOURCE[0]}")"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

BIN="target/release/pdf2md-desktop"

need() {
  command -v "$1" >/dev/null 2>&1 && return 0
  echo "Fehlt: $1 – $2" >&2
  exit 1
}

build() {
  need node "Node.js installieren: https://nodejs.org"
  need cargo "Rust installieren: https://rustup.rs"
  if command -v pnpm >/dev/null 2>&1; then
    pnpm install && pnpm build
  else
    npm install && npm run build
  fi
  cargo build --release
}

if [ "$1" = "--rebuild" ]; then
  shift
  build
elif [ ! -x "$BIN" ]; then
  build
fi

exec "$BIN" "$@"
