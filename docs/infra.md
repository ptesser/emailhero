# Infrastructure

Internal notes on repository hooks, automation scripts, and CI workflows.

## Git hooks

- `.githooks/commit-msg` calls `scripts/lint-commit-msg.sh` on every commit message.
- `scripts/install-hooks.sh` sets `core.hooksPath` to `.githooks` for the current clone.

## Scripts

Every repeatable development task lives in `scripts/` as an executable script with `--help`.

| Script | Purpose |
|---|---|
| `scripts/install-hooks.sh` | Enable `.githooks` for this clone |
| `scripts/lint-commit-msg.sh` | Validate Conventional Commits format, scopes, line length, and trailers |
| `scripts/lint-commit-msg.test.sh` | Test cases for `scripts/lint-commit-msg.sh` |
| `scripts/security.sh` | Run `gitleaks`, `trivy`, and `zizmor` in pinned Docker images |

### Commit message rules

`scripts/lint-commit-msg.sh` is the single source of truth for allowed types and scopes. During
review, `fixup!`, `squash!`, and `amend!` headers are accepted; CI invokes `--final` to refuse them
before merge.

### Security scans

`scripts/security.sh` runs four checks using pinned image digests:

- `secrets`: `gitleaks` against the git history, configured by `.gitleaks.toml`.
- `dependencies`: `trivy` vulnerability scan (`HIGH`, `CRITICAL`) including dev dependencies.
- `config`: `trivy` misconfiguration scan (`MEDIUM`, `HIGH`, `CRITICAL`).
- `workflows`: `zizmor` static analysis of `.github/`.

If an intentional exception is needed later for `trivy`, add `.trivyignore.yaml` with a concise
statement for each entry; `scripts/security.sh` picks it up automatically when present.

## CI workflows

- `.github/workflows/static-checks.yaml`: runs `scripts/lint-commit-msg.test.sh` and lints every
  non-merge commit of a pull request with `--final`.
- `.github/workflows/security.yaml`: runs the four `scripts/security.sh` checks on pull requests,
  pushes to `main`, and weekly on Mondays at 05:00 UTC.

All GitHub Actions use pinned commit SHAs and minimal `permissions`.
