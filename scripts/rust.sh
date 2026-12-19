#!/usr/bin/env bash
# Runs cargo for workspaces/core in a Docker container so Rust is not required on the host.
set -euo pipefail

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<'EOF'
usage: scripts/rust.sh <cargo-args...>

Runs cargo inside Docker for workspaces/core (for example: scripts/rust.sh test).
Override the container image with EMAIL_ENHANCER_RUST_IMAGE.
EOF
  exit 0
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
core="${root}/workspaces/core"
image="${EMAIL_ENHANCER_RUST_IMAGE:-rust:1-bookworm}"
cargo_cache="email-enhancer-cargo-cache"
target_cache="email-enhancer-core-target"

exec docker run --rm -i --init \
  --user "$(id -u):$(id -g)" \
  --env HOME=/tmp/home \
  --env CARGO_HOME=/cargo \
  --env CARGO_TARGET_DIR=/target \
  --volume "${core}:${core}" \
  --volume "${cargo_cache}:/cargo" \
  --volume "${target_cache}:/target" \
  --workdir "${core}" \
  --entrypoint sh "${image}" -c 'mkdir -p "$HOME" /cargo /target && exec cargo "$@"' cargo "$@"
