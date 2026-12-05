# V0.11.68 release candidate record

Prepared 2026-12-05. It replaces V0.10.12. **This candidate is not approved and is not a published artifact.** The record
names the candidate and says what has to happen before it can be signed off.

## The candidate

The commit titled `Update V0.11.68`, product version `0.11.68`, on `main`. A commit cannot name its own hash:
`git log -1 --format=%H --grep="^Update V0.11.68$"` gives it. At the time of writing the 0.11 commits are **not pushed**, so no
CI run, image or installer exists for it. A later code change makes a new candidate and voids the sign-offs it touches.

## What upgrading from 0.10 brings

| | |
|---|---|
| Migrations | `0111` audit chain (four columns on `system_audit_events`), `0112` removes old unanswered-question findings, `0113` event routine cap. 113 files, all locked and unchanged. **Never applied to a database by the author** |
| New settings | The system setting *Require two-step sign-in* (default *Nobody*); `REPOMEMO_VECTOR_PRECISION` (default `full`) |
| Behaviour | Outbound webhooks and chat messages no longer follow `HTTP_PROXY`. New passwords that are common, or made of the email, name or product name, are refused. The web app keeps its access token in memory only |
| Archives | The workspace archive format was not changed by this line; the audit chain is not part of a workspace archive |
| Before upgrading | Back up, as for any release that has a migration |

## Checks repeated on the candidate

| Check | Result |
|---|---|
| Version agreement, container files, released migrations, generated types, `docs:check`, `routes:check` | Pass |
| Troubleshooting coverage | Passes. It failed from V0.11.52 until this release, which adds the missing row |
| `npm run typecheck`, `cargo fmt --all --check` | Pass |
| Rust compile (`cargo check`, `clippy`) | **Not repeated on the candidate**: the machine's disk was full. The last compile was at V0.11.66; the Rust changes since are formatting. Clippy is known to refuse two unused imports in `crates/api/src/agent.rs` |
| `check-templates`, `check-desktop`, `styles:check`, `a11y:check` | **Fail**, as described in the [evidence record](release-evidence-0.11.67.md#static-checks-on-this-commit). All four failed before the line |
| Rust and web tests, web build, bundle budget, dependency audits, scanners, CI | **Not run** |
| Walkthrough, browser journeys, pilot, upgrade and restore exercise, installers and signatures | **Not done** |

## Before it can be signed off

1. Free disk space, then run `cargo fmt --all --check`, `cargo clippy --workspace --exclude repomemo-desktop --all-targets -- -D warnings`
   and `cargo test --workspace --exclude repomemo-desktop`.
2. Run `npm run test:web`, build the web app and record the first-load budget (`npm run bundle:check`).
3. Fix the four failing static checks and clippy, or decide in writing to accept them.
4. Push, and get CI green; correct the browser journeys until they pass and make the job blocking.
5. Walk the [0.11 sheet](release-evidence-0.11.67.md#walkthrough-sheet); upgrade a copy of a real 0.10 environment and restore a
   backup of it.
6. Close or accept the open findings of the [0.11 security review](../security/2026-12-05-0.11-security-review.md) and of any
   wider audit of the product. The 0.11 review covered the surfaces its row names, not the whole product.
7. Run the 0.10 pilot rows (V0.10.0 to V0.10.11), which are all still planned and are the condition for 1.0.

Any fix from these steps changes the code: name the new candidate here and repeat what it affects.
