# Guidelines for AI assistants working on RepoMemo

## How to work

- Apply the **ponytail** skill ([.claude/skills/ponytail/SKILL.md](.claude/skills/ponytail/SKILL.md), from <https://github.com/DietrichGebert/ponytail>) to every task in this repository: the smallest complete change, reusing what is here first.
- Write and review code against [docs/CODE_QUALITY.md](docs/CODE_QUALITY.md): its **Must** rules apply to every change, its definition of done to every hand-over, and a code review cites its rule numbers.

## Testing and running

- **Never start a server or run a build to test locally.** That means no `repomemo-server`, no Vite dev server, no Tauri app, no `cargo build`, no extra target folders and no smoke binaries. The maintainer runs and tests the application themselves.
- Hand over finished work with what changed and what to try, so it can be tested by hand.
- If a lighter check seems useful (`cargo check`, `cargo test`, `npm run typecheck`), ask first instead of assuming it is wanted.

## Where things are documented

- [mindmap/FUNCTIONAL_MINDMAP.md](mindmap/FUNCTIONAL_MINDMAP.md): what the product does.
- [mindmap/TECHNICAL_MINDMAP.md](mindmap/TECHNICAL_MINDMAP.md): how it works.
- [mindmap/ROADMAP.md](mindmap/ROADMAP.md): what has shipped and what comes next.
- `mindmap/RELEASES_<minor>.md` ([0.1](mindmap/RELEASES_0.1.md), [0.2](mindmap/RELEASES_0.2.md), [0.3](mindmap/RELEASES_0.3.md), [0.4](mindmap/RELEASES_0.4.md), [0.5](mindmap/RELEASES_0.5.md), [0.6](mindmap/RELEASES_0.6.md), [0.7](mindmap/RELEASES_0.7.md), [0.8](mindmap/RELEASES_0.8.md), [0.9](mindmap/RELEASES_0.9.md), [0.10](mindmap/RELEASES_0.10.md), [0.11](mindmap/RELEASES_0.11.md), [0.12](mindmap/RELEASES_0.12.md), [0.13](mindmap/RELEASES_0.13.md), [0.14](mindmap/RELEASES_0.14.md), [0.15](mindmap/RELEASES_0.15.md), [0.16](mindmap/RELEASES_0.16.md), [0.17](mindmap/RELEASES_0.17.md), [0.18](mindmap/RELEASES_0.18.md), [0.19](mindmap/RELEASES_0.19.md), [0.20](mindmap/RELEASES_0.20.md), [0.21](mindmap/RELEASES_0.21.md), [0.22](mindmap/RELEASES_0.22.md)): one row per release of a minor line, with its track and type. A release updates its row; a new minor line gets a new file.
- [docs/USER_GUIDE.md](docs/USER_GUIDE.md): a light, human-oriented tour of what the product offers, for users and admins. Update it when a user-visible feature ships.
- [docs/DEVELOPMENT_COMMANDS.md](docs/DEVELOPMENT_COMMANDS.md): commands and every server setting.
- [docs/AI_PROVIDERS.md](docs/AI_PROVIDERS.md): how the AI providers that take more than a key are connected.
- [docs/TEMPLATES.md](docs/TEMPLATES.md): how to write a workspace template (`npm run templates:check` checks it).
- [docs/CODE_QUALITY.md](docs/CODE_QUALITY.md): the code quality referential: rules, severity, score and how to run a full review. Reviews are written to `mindmap/analysis/`.
- [docs/SECURITY_SWEEPS.md](docs/SECURITY_SWEEPS.md): the recurring security checks, what each reads and where its findings go. For a security review, use the `/security-sweep` skill (`.claude/skills/security-sweep/SKILL.md`); reviews are written to `mindmap/security/`.

Keep the mindmaps current when behavior, routes, settings or migrations change.

## Web client conventions

- Errors and success messages are toasts (`showToast` or `<Toast />`), never inline banners.
- Backgrounds and text use pure greys with no shared hue; follow [DESIGN.md](DESIGN.md).
