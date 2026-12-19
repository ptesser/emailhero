#!/usr/bin/env bash
set -euo pipefail

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<'EOF'
usage: scripts/install-hooks.sh

Configures this clone to run Git hooks from .githooks/.
EOF
  exit 0
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."
git config core.hooksPath .githooks
