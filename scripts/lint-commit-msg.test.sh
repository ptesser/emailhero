#!/usr/bin/env bash
# Cases of scripts/lint-commit-msg.sh; run by CI before it lints the commits of a PR.
set -euo pipefail

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<'EOF'
usage: scripts/lint-commit-msg.test.sh

Runs the test cases for scripts/lint-commit-msg.sh.
EOF
  exit 0
fi

lint="$(dirname "${BASH_SOURCE[0]}")/lint-commit-msg.sh"
failures=0

check() {
  local expected="$1" message="$2"
  shift 2
  if printf '%s\n' "$message" | "$lint" "$@" >/dev/null; then actual=pass; else actual=fail; fi
  if [ "$actual" != "$expected" ]; then
    echo "expected $expected, got $actual: ${*:+$* }'${message%%$'\n'*}'"
    failures=$((failures + 1))
  fi
}

check pass 'feat(core): add sqlite workspace store'
check pass 'feat(client): add dashboard page'
check pass 'feat(ops): add commit linter'
check pass 'docs: explain the setup'
check pass 'ci(ops): run security checks'
check fail 'feat(nope): add widget'
check fail 'feature(ops): add widget'
check fail 'feat(ops): add widget.'
check fail $'feat(ops): add widget\nno blank line'
check fail $'feat(ops): add widget\n\nCo-Authored-By: someone'
check pass 'fixup! feat(ops): add commit linter'
check pass 'amend! feat(ops): add commit linter'
check fail 'fixup! feat(ops): add commit linter' --final
check fail 'squash! feat(ops): add commit linter' --final
check fail 'amend! feat(ops): add commit linter' --final
check pass 'feat(ops): add commit linter' --final
check pass 'docs: explain the setup' --final
check pass 'Revert "feat(ops): add commit linter"' --final

if [ "$failures" -gt 0 ]; then
  echo "$failures case(s) failed"
  exit 1
fi
echo "all cases passed"
