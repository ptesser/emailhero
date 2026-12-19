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
image="${EMAIL_ENHANCER_RUST_IMAGE:-rust:1.100.1-bookworm@sha256:06c6f058ead65e977c85a8efe6896e543d0785db44c185831733b58ec74084cd}"
# Host folders, not named volumes: Docker creates those owned by root and --user cannot write to them.
cache="${XDG_CACHE_HOME:-$HOME/.cache}/email-enhancer"
mkdir -p "${cache}/cargo" "${cache}/target"

exec docker run --rm -i --init \
  --user "$(id -u):$(id -g)" \
  --env HOME=/tmp/home \
  --env CARGO_HOME=/cargo \
  --env CARGO_TARGET_DIR=/target \
  --volume "${core}:${core}" \
  --volume "${cache}/cargo:/cargo" \
  --volume "${cache}/target:/target" \
  --workdir "${core}" \
  --entrypoint sh "${image}" -c 'mkdir -p "$HOME" && exec cargo "$@"' cargo "$@"
