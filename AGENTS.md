# AGENTS.md

Email Enhancer: a collection of local-only tools to improve email operations. The first tool is a
local multi-provider email client (Google first) supporting analytics dashboards, AI assistance, and
advanced search.

Code, comments, commits, APIs, and documentation are in English.

## Workspaces

`workspaces/core` is scaffolded; `workspaces/client` and `fixtures` are planned.

| Path | Content | Commit scope |
|---|---|---|
| `workspaces/core` | Rust crate: providers, SQLite stores (`workspace.db` / `cache.db`), search, analytics, AI, export/import | `core` |
| `workspaces/client` | Angular desktop UI and Tauri v2 shell (`src-tauri/`) | `client` |
| `scripts` | Repository automation, hooks, and checks | `ops` |
| `docs` | Internal architecture and infrastructure documentation | `docs` |
| `fixtures` | Synthetic scenarios independent of real accounts | `fixtures` |

## Rules

1. Configuration over code; generate code where a schema already says it all.
2. Generated files are regenerated, never edited. List them in a `scripts/generated-paths.sh` once
   generators exist.
3. Local-only by default: do not send emails, metadata, tokens, or attachments to external services
   without explicit opt-in from the user.
4. No secret, OAuth token, or real email data in the repository or in an image. Tests and fixtures
   use synthetic data only.
5. A change includes its tests beside the code it covers.
6. Comments only for what the code cannot say.
7. Prefer an established, stable, and maintained library over writing our own: look for one first,
   and say why when none fits.
8. Reuse existing code and keep shared logic centralized; write small, clear, readable, and
   extensible functions.
9. A change to the infrastructure, scripts, hooks, or CI updates `docs/infra.md` in the same change.
   Update architectural docs in `docs/` as tools and contracts are added.
10. A development task that will be done again (generating code or fixtures, seeding, setting up a
    local stack, checking a convention) becomes a runnable script in `scripts/`, or beside what it
    serves, with a `--help`; rerun it instead of repeating its steps by hand.
11. Do not make autonomous product decisions (scope, behavior, UX, data retention): present options
    and a recommendation first.

## Commits

- Run `scripts/install-hooks.sh` once per clone.
- Format: `type(scope): subject`, the scope optional, see `scripts/lint-commit-msg.sh --help`.
- `fixup!`, `squash!`, and `amend!` commits are fine during review; squash them before merging, CI
  refuses them.
- Small and atomic, one concern each; every commit builds and passes its tests.
- No `Co-Authored-By` trailer.

## UI

Use Taiga UI components; every string is translatable, in English and Italian.

Follow Angular best practices (`angular.dev/style-guide`): standalone components, signals,
`OnPush`, built-in control flow (`@if`, `@for`, `@switch`), and `inject()`.

Components are small, reusable, and dumb: inputs in, outputs out. Only pages and containers inject
services or invoke Tauri commands.

Folders follow features, not component size. One folder per component or page holding its `.ts`,
`.html`, `.scss`, and `.spec.ts`; page names end in `-page`.

## Architecture

See [docs/architecture.md](docs/architecture.md) for the confirmed stack (Tauri v2, Angular, Rust
core), split SQLite design (`workspace.db` / `cache.db`), BYO Google OAuth, AI provider policy, and
export/import contract.
