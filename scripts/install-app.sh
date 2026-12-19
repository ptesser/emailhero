#!/usr/bin/env bash
# Builds the desktop app and installs it, or updates the installed one.
set -euo pipefail

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<'EOF'
usage: scripts/install-app.sh [folder]

Builds the macOS app from the current sources and puts it in the folder (default: /Applications),
in place of the version already there. Run it again after a git pull to update.
The local data is elsewhere and stays; the app migrates it when it starts.
Requires Node 24, yarn 1 and Rust on the host.
EOF
  exit 0
fi

if [ "$(uname -s)" != "Darwin" ]; then
  echo "only macOS is supported: elsewhere use the installers of 'yarn app:build'" >&2
  exit 1
fi

# rustup may have been installed after this terminal was opened
if ! command -v cargo >/dev/null && [ -f "$HOME/.cargo/env" ]; then
  # shellcheck source=/dev/null
  . "$HOME/.cargo/env"
fi
for tool in node yarn cargo; do
  if ! command -v "${tool}" >/dev/null; then
    echo "${tool} is missing, see README.md" >&2
    exit 1
  fi
done

folder="$(cd "${1:-/Applications}" && pwd -P)"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
app="Email Enhancer.app"
installed="${folder}/${app}"

refuse_if_open() {
  if pgrep -f "${installed}/Contents/MacOS/" >/dev/null; then
    echo "${installed} is open: quit it and run this again" >&2
    exit 1
  fi
}

refuse_if_open
cd "${root}/workspaces/client"
yarn install --frozen-lockfile
yarn app:build --bundles app
refuse_if_open

# copied beside the old one first, so that a failed copy leaves it in place
new="${folder}/.${app}.new"
rm -rf "${new}"
ditto "src-tauri/target/release/bundle/macos/${app}" "${new}"
rm -rf "${installed}"
mv "${new}" "${installed}"
echo "installed ${installed}"
