# Infrastructure

Internal notes on repository hooks, automation scripts, and CI workflows.

## Git hooks

- `.githooks/commit-msg` calls `scripts/lint-commit-msg.sh` on every commit message.
- `scripts/install-hooks.sh` sets `core.hooksPath` to `.githooks` for the current clone.

## Scripts

Every repeatable development task lives in `scripts/` as an executable script with `--help`.

| Script | Purpose |
|---|---|
| `scripts/generated-paths.sh` | List generated paths and the command that writes each |
| `scripts/install-hooks.sh` | Enable `.githooks` for this clone |
| `scripts/lint-commit-msg.sh` | Validate Conventional Commits format, scopes, line length, and trailers |
| `scripts/lint-commit-msg.test.sh` | Test cases for `scripts/lint-commit-msg.sh` |
| `scripts/rust.sh` | Run cargo for `workspaces/core` in a pinned Docker image |
| `scripts/security.sh` | Run `gitleaks`, `trivy`, and `zizmor` in pinned Docker images |

### Commit message rules

`scripts/lint-commit-msg.sh` is the single source of truth for allowed types and scopes. During
review, `fixup!`, `squash!`, and `amend!` headers are accepted; CI invokes `--final` to refuse them
before merge.

### Rust in Docker

`scripts/rust.sh` mounts `workspaces/core` and keeps the cargo registry and build output in
`${XDG_CACHE_HOME:-~/.cache}/email-enhancer`. The image has no `rustfmt` or `clippy`.

Docker covers the core crate, not the whole desktop app:

| Task | In Docker |
|---|---|
| Build and test `workspaces/core` | Yes |
| Build and test the Angular UI | Yes |
| Linux bundles (`.AppImage`, `.deb`) | Yes |
| macOS bundle (`.dmg`) | No, needs a macOS host or CI runner |
| Windows bundles (`.msi`, `.exe`) | No, built on a Windows host or CI runner |
| Running the app (native window, OS keychain) | No, runs on the host with Rust installed |

### Security scans

`scripts/security.sh` runs four checks using pinned image digests:

- `secrets`: `gitleaks` against the git history, configured by `.gitleaks.toml`.
- `dependencies`: `trivy` vulnerability scan (`HIGH`, `CRITICAL`) including dev dependencies.
- `config`: `trivy` misconfiguration scan (`MEDIUM`, `HIGH`, `CRITICAL`).
- `workflows`: `zizmor` static analysis of `.github/`.

If an intentional exception is needed later for `trivy`, add `.trivyignore.yaml` with a concise
statement for each entry; `scripts/security.sh` picks it up automatically when present.

## Client

`workspaces/client` needs Node 24 (`.tool-versions`), yarn 1, and, for the desktop window, Rust from
`rustup` on the host. From that folder:

| Command | Purpose |
|---|---|
| `yarn start` | UI in the browser, in English; `yarn start -c it` for Italian |
| `yarn app:dev` | Desktop app with live reload, in English only |
| `yarn app:build` | Both languages and the installers of the current system |
| `yarn extract-i18n` | Update `src/locale` from the templates |
| `yarn icons` | Regenerate `src-tauri/icons` from `src-tauri/icon.svg` |

`scripts/generated-paths.sh` lists the files these commands write; never edit them by hand.

## CI workflows

- `.github/workflows/static-checks.yaml`: runs `scripts/lint-commit-msg.test.sh` and lints every
  non-merge commit of a pull request with `--final`; runs the `workspaces/core` tests,
  and the lint, tests, translations and build of `workspaces/client`.
- `.github/workflows/security.yaml`: runs the four `scripts/security.sh` checks on pull requests,
  pushes to `main`, and weekly on Mondays at 05:00 UTC.

All GitHub Actions use pinned commit SHAs and minimal `permissions`.
