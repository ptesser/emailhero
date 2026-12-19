#!/usr/bin/env bash
# Scans the repository: secrets in git history, vulnerable dependencies, unsafe config, workflows.
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  cat <<'EOF'
usage: scripts/security.sh [secrets|dependencies|config|workflows]...

Runs repository security scans in pinned Docker containers.
With no arguments, runs all four checks.
EOF
  exit 0
fi

GITLEAKS=zricethezav/gitleaks:v8.30.1@sha256:c00b6bd0aeb3071cbcb79009cb16a60dd9e0a7c60e2be9ab65d25e6bc8abbb7f
TRIVY=aquasec/trivy:0.77.0@sha256:6c905f47039ccead7e05e9c452b9a880e02d5a410d7eb6b70fa71fd9f7f54a36
ZIZMOR=ghcr.io/zizmorcore/zizmor:1.33.1@sha256:ecd3ffe6158de1322e05a044ed43749bee12b1dccb7e1a7859bc6ac4b2a1c516

trivy() {
  local ignore_args=()
  if [ -f .trivyignore.yaml ]; then
    ignore_args=(--ignorefile .trivyignore.yaml)
  fi
  docker run --rm -v "${PWD}:/repo:ro" -v email-enhancer-trivy-cache:/root/.cache -w /repo "$TRIVY" \
    fs --quiet --exit-code 1 ${ignore_args[@]+"${ignore_args[@]}"} \
    --skip-dirs '**/node_modules' --skip-dirs '**/dist' --skip-dirs '**/.venv' "$@" .
}

secrets() { docker run --rm -v "${PWD}:/repo:ro" "$GITLEAKS" git --no-banner --redact --verbose /repo; }
dependencies() { trivy --scanners vuln --include-dev-deps --severity HIGH,CRITICAL; }
config() { trivy --scanners misconfig --severity MEDIUM,HIGH,CRITICAL; }
workflows() { docker run --rm -v "${PWD}:/repo:ro" -w /repo "$ZIZMOR" --offline --no-progress --min-severity medium .github; }

status=0
for check in "${@:-secrets dependencies config workflows}"; do
  for name in $check; do
    echo "== $name"
    "$name" || { echo "$name failed"; status=1; }
  done
done
exit $status
