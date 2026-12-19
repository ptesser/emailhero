# Email Enhancer

Local-only toolkit to improve email operations.

Planned first tool: a local multi-provider email client (starting with Google/Gmail) with analytics
dashboards, AI assistance, and advanced search.

## Setup

Install the repository Git hooks once per clone:

```bash
scripts/install-hooks.sh
```

## Run the app

Requires Node 24, yarn 1 and Rust from [rustup](https://rustup.rs):

```bash
cd workspaces/client
yarn install
yarn app:dev
```

`yarn app:dev` runs in English only.

## Install and update the app

On macOS, with the same requirements:

```bash
scripts/install-app.sh
```

It builds the app in both languages and puts it in `/Applications`. To update, quit the app, run
`git pull` and then the script again: the local data stays.

To connect a Google account, follow [docs/google-setup.md](docs/google-setup.md).

## Checks

Run the commit message linter test suite:

```bash
scripts/lint-commit-msg.test.sh
```

Run the core tests (requires Docker, not Rust):

```bash
scripts/rust.sh test
```

Run the client checks (requires Node 24 and yarn 1):

```bash
cd workspaces/client && yarn install && yarn lint && yarn test
```

Run the same security scans used in CI (requires Docker):

```bash
scripts/security.sh
```

See [AGENTS.md](AGENTS.md) for repository conventions, [docs/architecture.md](docs/architecture.md)
for the confirmed architecture, and [docs/infra.md](docs/infra.md) for hooks, scripts, and CI
details.
