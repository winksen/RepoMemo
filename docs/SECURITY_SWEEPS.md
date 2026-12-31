# Security sweeps

How RepoMemo's security is checked again and again, not only once per review. Each layer of the product is read by at least one
check that runs on its own schedule, and each check says where its findings go. The first full audit, which set this up, is the
[December audit](../mindmap/security/2026-12-02-0.12-security-audit.md); its fixes are the rows of [the audit's index](../mindmap/security/2026-12-02-security-audit-rows.md).

## What runs, and when

| When | Check | What it reads | Where | Blocks |
|---|---|---|---|---|
| Every push and pull request | Rust advisories, npm production advisories (high), action and image pins, rustfmt and clippy | Dependencies of the workspace, the workflows | `.github/workflows/ci.yml` | Once `main` is [protected](CODE_QUALITY.md#1-gate-the-pipeline) (GATE-3); until then a red job is repaired before anything else lands |
| The extended checks: each night that `main` changed, a release tag, or by hand | Image scan, headers and origins through the real images | The four images, the proxies | `.github/workflows/extended.yml` | A release is not drafted without it |
| Every month | Dependabot | Cargo, npm, actions, base images, compose images | `.github/dependabot.yml` | Opens pull requests |
| Every week (Monday, 04:17 UTC) and by hand | **Security sweep** workflow | The whole Rust workspace with the desktop crate; every npm dependency at moderate; every commit for secrets (gitleaks); the tree for vulnerabilities, secrets and misconfiguration (Trivy); the **released** images again; the workflows (zizmor); the code (Semgrep, reported) | `.github/workflows/security-sweep.yml` | No: a red job is triaged the same week |
| When you want, on your machine | Local scan | cargo-deny, npm audit, and osv-scanner and gitleaks when installed | `node scripts/security-scan.mjs` | Exit code |
| Every month, and before closing a minor line | **Security sweep** by Claude Code: the code changed since the last review, plus one deep layer in rotation | Every layer, by reading the code and tracing each candidate | `/security-sweep` (`.claude/skills/security-sweep/SKILL.md`) | Writes a review and proposes rows |
| At the end of each minor line | The line's security review row | The line's new routes, screens and settings | The line's release index | The line's exit |
| Every release tag | Signed build attestation and SBOM for the images; signed desktop updates | What is published | `.github/workflows/release-images.yml`, the desktop workflows | Yes |
| Before 1.0, then once a year | An outside penetration test and fuzzing of the document readers | Everything a reviewer reading code cannot prove | Not automated | Release decision |

The layers the deep pass rotates through: authentication and sessions; authorization and tenant isolation; files, parsers,
import, export and backup; outbound calls, integrations, git and mail; the web client, the desktop shell and the console; CAIRN,
MCP and availability; dependencies, CI, containers and deployment. Seven layers, one a month: each is read in depth at least
twice a year, and the changed code every month.

## Running the monthly sweep

In Claude Code, in the repository: type `/security-sweep`. It reads, runs the local scan, and writes
`mindmap/security/<date>-security-sweep.md` with new `🔜` rows in the open release index. It never builds, starts or commits
anything; you review the rows and commit them.

To have it run by itself, schedule it once:

- **Claude desktop app:** a scheduled task in this folder with the prompt `/security-sweep`, monthly (for example the first
  Monday, after the weekly workflow has run).
- **Claude Code in the cloud:** a routine with the same prompt (`/schedule` in Claude Code).

Give it the summary of the latest **Security sweep** workflow run if you have it: the static analysis and misconfiguration
reports are only in that run.

## What to do with a finding

| Severity | Fix within | Where it goes |
|---|---|---|
| Critical | A day: a release of its own, before anything else | A row at the head of the open line, and a note in the changelog |
| High | A week | A row before the open line's closing security review |
| Medium | The open line | A row before the open line's closing security review |
| Low, Info | When it fits | A row in the open or next line, or a hardening note in the review |

An advisory or a scanner finding that does not apply is **accepted** where the scanner reads it, with the reason and a date to
look again: `deny.toml` for Rust, `.trivyignore` for images and the tree, `.gitleaksignore` for a test fixture that looks like
a secret. An accepted finding past its date is a finding again.

A finding is never fixed silently: its row, its changelog entry and its review line name each other, as every earlier review
does.
