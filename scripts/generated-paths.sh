#!/usr/bin/env bash
# Generated paths of the repository and the command that writes each.
set -euo pipefail

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<'EOF'
usage: scripts/generated-paths.sh

Prints one generated path per line, a tab, and the command that regenerates it.
EOF
  exit 0
fi

printf '%s\t%s\n' \
  'workspaces/client/src/locale/messages.xlf' 'yarn extract-i18n in workspaces/client' \
  'workspaces/client/src-tauri/icons/*' 'yarn icons in workspaces/client'
