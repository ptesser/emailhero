#!/usr/bin/env bash
# Commit message rules from AGENTS.md "Commits". Used by the commit-msg hook and CI,
# so the type and scope lists live only here.
set -euo pipefail

TYPES='feat|fix|chore|refactor|docs|test|perf|ci|revert'
SCOPES='core|client|fixtures|test|e2e|ops|docs'
MAX=100

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<EOF
usage: scripts/lint-commit-msg.sh [--final] [FILE]  lint a commit message (FILE or stdin)
       scripts/lint-commit-msg.sh --scopes          print the allowed scopes
Prints one problem per line and exits 1 when there is any.
Format: 'type(scope): subject' or 'type: subject'; the scope is optional.
Types: ${TYPES//|/ }
Scopes: ${SCOPES//|/ }
fixup!, squash! and amend! commits are accepted while a branch is in review;
--final, used by CI, refuses them, so they are squashed before the merge.
EOF
  exit 0
fi
if [ "${1:-}" = "--scopes" ]; then
  echo "${SCOPES//|/ }"
  exit 0
fi

final=false
if [ "${1:-}" = "--final" ]; then
  final=true
  shift
fi

msg="$(cat "${1:-/dev/stdin}")"
header="$(printf '%s\n' "$msg" | head -n 1)"
problems=""
add() { problems="${problems}$1"$'\n'; }

case "$header" in
  'fixup! '*|'squash! '*|'amend! '*)
    if $final; then
      add "squash it before the merge: git rebase --autosquash <base>"
    fi
    ;;
  'Revert "'*) ;;
  *)
    if ! printf '%s\n' "$header" | grep -qE "^($TYPES)(\(($SCOPES)\))?!?: [^ ]"; then
      if printf '%s\n' "$header" | grep -qE "^($TYPES)\([^)]*\)!?: "; then
        scope="$(printf '%s\n' "$header" | sed -E 's/^[a-z]+\(([^)]*)\).*/\1/')"
        add "scope '$scope' is not allowed; use one of: ${SCOPES//|/ }"
      else
        add "header must be 'type(scope): subject' with type one of: ${TYPES//|/ }"
      fi
    fi
    case "$header" in *.) add "header must not end with a dot" ;; esac
    ;;
esac

second="$(printf '%s\n' "$msg" | sed -n '2p')"
if [ -n "$second" ]; then
  add "leave a blank line between the header and the body"
fi

n=0
while IFS= read -r line; do
  n=$((n + 1))
  case "$line" in *' '*) ;; *) continue ;; esac
  if [ "${#line}" -gt "$MAX" ]; then
    if [ "$n" -eq 1 ]; then
      add "header is ${#line} characters, the limit is $MAX: shorten it"
    else
      add "body line $n is ${#line} characters, the limit is $MAX: wrap it"
    fi
  fi
done <<<"$msg"

if printf '%s\n' "$msg" | grep -qi '^co-authored-by:'; then
  add "no Co-Authored-By trailer"
fi

if [ -n "$problems" ]; then
  printf '%s' "$problems"
  exit 1
fi
