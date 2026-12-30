# Contributing

Thank you for helping. By taking part you agree to the [code of conduct](CODE_OF_CONDUCT.md). Contributions are licensed under the
[MIT license](LICENSE); the name and logo follow the [name and logo policy](TRADEMARK.md).

## Before you start

- **A security problem** is reported privately, never in an issue: see [SECURITY.md](SECURITY.md).
- **A bug or an idea** starts as an issue. For anything larger than a small fix, wait for an answer before building it.
- **A question** about using or installing RepoMemo: [SUPPORT.md](SUPPORT.md).

## Set up

You need Rust (stable, 1.89 or newer, through rustup, which installs the exact version `rust-toolchain.toml` names), Node 22.12 or newer and npm 10. [Development commands](docs/DEVELOPMENT_COMMANDS.md) says how
to run the server, the web client and the desktop app.

## Check your change

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --exclude repomemo-desktop
npm run clippy:check   # on Windows
npm run typecheck
npm run lint
npm run test:web
npm run docs:check
```

CI runs more: the checks named `*:check` in [package.json](package.json) and the container jobs.

## Conventions

- The smallest complete change. Reuse what is there before adding a dependency or a layer.
- Errors and success messages in the web client are toasts. Colours follow [DESIGN.md](DESIGN.md).
- A released database migration is never edited: add a new one, in both the SQLite and the PostgreSQL sets.
- Keep the guides and [mind maps](mindmap/) true when behaviour, routes, settings or migrations change.

## Commits and pull requests

A commit title says the outcome, in sentence case, about 60 characters at most. The body is a short list, `- area: what changed`
(`server`, `web`, `storage`, `ci`, `deps`, `security`, `tests`, `docs`). The maintainers number releases (`v0.11.N`) when they take a
change, so leave the version alone.

One pull request does one thing. Say what you tried and what you did not. Someone who did not write it reads it against the
[code quality referential](docs/CODE_QUALITY.md) before it is merged.
