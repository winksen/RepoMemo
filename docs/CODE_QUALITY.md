# Code quality referential

The rules RepoMemo's code is written and reviewed against, whoever or whatever wrote it. Every code review, by a person or an
assistant, uses this file as its reference and cites its rule numbers. Security has its own programme in
[Security sweeps](SECURITY_SWEEPS.md); this file covers only the coding rules that support it.

## The sections at a glance

For people: what each section protects, in one line. The weight is its share of the score.

| # | Section | The question it answers | Weight |
|---|---|---|---|
| 1 | [GATE: the pipeline](#1-gate-the-pipeline) | Does a clean copy build, and does something refuse bad code? | 12 |
| 2 | [REV: change and review](#2-rev-change-and-review) | Is each change small, explained and looked at? | 5 |
| 3 | [SLOP: signs of careless generated code](#3-slop-signs-of-careless-generated-code) | Is there copied, dead, speculative or decorative code? | 7 |
| 4 | [ARCH: structure](#4-arch-structure) | Does each piece have one place, and do dependencies point one way? | 7 |
| 5 | [CPLX: size and complexity](#5-cplx-size-and-complexity) | Can one person hold a function in their head? | 7 |
| 6 | [TS: TypeScript](#6-ts-typescript) | Do the types tell the truth? | 7 |
| 7 | [REACT: components, state and server data](#7-react-components-state-and-server-data) | Do the screens follow React's rules? | 8 |
| 8 | [RUST: errors, panics and types](#8-rust-errors-panics-and-types) | Can bad input crash it, and are failures reported? | 9 |
| 9 | [ASYNC: concurrency](#9-async-concurrency) | Can it block, race, leak a task or lose work? | 5 |
| 10 | [DATA: storage and integrity](#10-data-storage-and-integrity) | Can someone's data be lost or half written? | 7 |
| 11 | [SEC: trust boundaries](#11-sec-trust-boundaries) | Is everything from outside checked where it enters? | 6 |
| 12 | [TEST: proof](#12-test-proof) | Would a test fail if the code were wrong, and was it run? | 10 |
| 13 | [UI: accessibility and speed](#13-ui-accessibility-and-speed) | Can everyone use it, quickly? | 4 |
| 14 | [DEP: dependencies](#14-dep-dependencies) | Is each dependency needed, pinned and safe? | 3 |
| 15 | [DOC: names, comments, guides](#15-doc-names-comments-guides) | Can the next reader understand why? | 3 |

Then: [how to use this file](#how-to-use-this-file), [severity, score and verdict](#severity-score-and-verdict),
[exceptions](#exceptions), [how to run a full review](#how-to-run-a-full-review), [lint settings](#lint-settings)
and [sources](#sources).

## How to use this file

**Must** is a condition: a change that breaks it is not finished. **Should** is the default: departing from it needs a reason
in the change. Limits apply to production code; tests are exempt from sections 5 and 8 unless a rule says otherwise.

**Old code and new code.** A change may not add a violation. Existing ones are debt: they are counted at each full review and
the count may only go down. A function already over a limit may be edited, but not made longer or more complex.

### Before writing (assistants and people)

1. Read the code the change touches and every caller of what it alters.
2. Search for an existing helper, component, hook or query. Name what was found, or say that nothing was.
3. Say which files change and which rule sections apply.

### Before handing over: the definition of done

All of these, or the work is reported as unfinished:

- [ ] No new violation of a **Must** rule in the changed lines.
- [ ] New behaviour has a test that would fail without it (TEST-1). A bug fix has a test that reproduces the bug (TEST-2).
- [ ] Every caller, fixture, generated file and guide affected is updated.
- [ ] Each check is listed as **run**, with its result, or **not run**. "Should pass" is not a result.
- [ ] Anything left out, guessed or not verified is named.

An assistant that may not run the tests here (see [CLAUDE.md](../CLAUDE.md)) says so. The proof is then the CI run of that
commit, which is why GATE-1 comes before everything else.

### Before a push: the second look

REV-3 asks for a reader who did not write the change. One look covers everything since the last push:

1. Open a **new** session, so that it knows nothing of how the change was made, and ask: *Review `origin/main..HEAD` against
   docs/CODE_QUALITY.md. Change nothing. Give each finding its rule, its file and line, and a concrete way it fails, and try to
   refute it before you report it.*
2. Where the change touches sign-in, permissions, a migration, backup, restore or deletion, a person reads that part too.
3. A Blocker or a High is repaired before the push. The rest gets a row.

## The rules

The last column says how a rule is checked: **CI** (blocks today; where the code already broke the rule, it blocks what is added, see
[lint settings](#lint-settings)), **Tool** (a command below; not blocking yet) or **Read**.

### 1. GATE: the pipeline

| Rule | Level | Condition | Check |
|---|---|---|---|
| GATE-1 | Must | The latest commit of `main` is green. When it is red, the next change repairs it; nothing else lands first. | CI |
| GATE-2 | Must | A clean clone builds. Every file a build or test reads is committed, or generated by a step that build runs. | CI |
| GATE-3 | Must | `main` refuses a push or merge whose required jobs did not pass: the one result *All checks* of `ci.yml`, which waits for every job that is not advisory. | Read |
| GATE-4 | Must | Toolchains are pinned to exact versions and raised on purpose: Rust, Node, linters, actions. | Read |
| GATE-5 | Must | Formatting, linting, type checking, tests and advisories each have a blocking job, for Rust **and** for TypeScript. | CI |
| GATE-6 | Must | A check is never removed, skipped, loosened or made advisory to get to green without a written reason and a date to restore it. | Read |
| GATE-7 | Should | Fast checks report first, and one failing check does not hide the results of the others. | Read |

### 2. REV: change and review

| Rule | Level | Condition | Check |
|---|---|---|---|
| REV-1 | Must | One purpose per change. Reformatting and moves are separate from behaviour. | Read |
| REV-2 | Must | At most 400 changed lines of hand-written code; beyond, split it or explain why not. About 100 is the aim. | Tool |
| REV-3 | Must | Someone other than the author's session reviews it against this file: a person, or a fresh assistant session without the author's context. Authentication, permissions, migrations, backup and deletion need a person. | Read |
| REV-4 | Must | The message says why, and what was not verified. | Read |
| REV-5 | Must | A reviewer's finding names the rule, the file and line, and a concrete way it fails. | Read |

### 3. SLOP: signs of careless generated code

Studies of assistant-written code find the same marks: more duplication, less reuse, swallowed errors and larger changes that
look plausible. These rules look for them.

| Rule | Level | Condition | Check |
|---|---|---|---|
| SLOP-1 | Must | No copy of existing logic. Duplicated lines stay under 1% per language, and no clone exceeds 25 lines. | Tool |
| SLOP-2 | Must | No dead code: unused import, variable, export, parameter, dependency or file; no commented-out code. | Tool |
| SLOP-3 | Must | Nothing speculative: no option, abstraction or "for later" branch without a present caller. | Read |
| SLOP-4 | Must | No swallowed failure: no empty `catch`, `.catch(() => undefined)`, `let _ =` or `.ok()` on a result that matters. Ignoring one needs a comment that says why it is safe. | CI, Read |
| SLOP-5 | Must | No defence against impossible cases: no null check the type rules out, no fallback that hides a bug behind a plausible value. | Tool, Read |
| SLOP-6 | Must | No placeholder: `todo!`, `unimplemented!`, `dbg!`, stub, fake data or "in a real application" in production code. | CI, Read |
| SLOP-7 | Must | Every API, option and package used exists in the pinned version. Check the lockfile or the documentation, not memory. | Read |
| SLOP-8 | Must | A comment does not repeat the code, tell the history of the change or address the reviewer. | Read |
| SLOP-9 | Should | A known limit is marked `shortcut: <the limit>, <when to upgrade>`. | Read |

### 4. ARCH: structure

| Rule | Level | Condition | Check |
|---|---|---|---|
| ARCH-1 | Must | Dependencies point one way: `domain` depends on no other crate; `storage`, `ai`, `git`, `ingestion` on `domain`; `api` on those; `server` on top. | Read |
| ARCH-2 | Must | HTTP handlers read the request, check permission, call one operation and shape the answer. Business rules live in `api` or `domain`, SQL only in `storage`. | Read |
| ARCH-3 | Must | No import cycle in the web client. | Tool |
| ARCH-4 | Must | A type that crosses the wire is defined once in Rust and generated for TypeScript. A client variant is derived from the generated type, not retyped. | CI, Read |
| ARCH-5 | Should | A crate's `lib.rs` declares and re-exports; it does not hold the implementation. | Read |
| ARCH-6 | Should | Files are grouped by feature, not by kind (`utils`, `helpers`, `misc`). | Read |

### 5. CPLX: size and complexity

| Rule | Level | Limit for new code | Check |
|---|---|---|---|
| CPLX-1 | Must | Rust function: 100 lines, cognitive complexity 25. | CI |
| CPLX-2 | Must | TypeScript function: cognitive complexity 15. A component or hook: 150 lines. | CI, Tool |
| CPLX-3 | Must | File: 800 lines of Rust without its tests, 400 of TypeScript. Generated files are exempt. | Tool |
| CPLX-4 | Must | At most 7 parameters in Rust and 5 in TypeScript; beyond, a struct or an object with names. | CI, Tool |
| CPLX-5 | Must | Nesting of 4 at most. Return early. | Tool |
| CPLX-6 | Should | A `match` or `switch` that dispatches calls a function per arm; an arm longer than 15 lines is extracted. | Read |

The numbers are tripwires, not science: Clippy's own defaults are used for Rust, and Sonar's 15 was found by trying it on
open-source projects. Splitting a clear function only to satisfy a counter breaks SLOP-3.

### 6. TS: TypeScript

| Rule | Level | Condition | Check |
|---|---|---|---|
| TS-1 | Must | `strict` stays on. New code is also clean under `noUnusedLocals`, `noUnusedParameters`, `noImplicitReturns`, `noImplicitOverride` and `noFallthroughCasesInSwitch`. | Tool |
| TS-2 | Must | No `any`, written or leaked from a library or `JSON.parse`. Use `unknown` and narrow it. | CI |
| TS-3 | Must | No `as` that changes the meaning of a value, no `as unknown as`, no `!`, without a comment that proves it. | CI, Read |
| TS-4 | Must | No floating promise. Each is awaited, returned, or given a handler; `void` only when the callee handles its own errors. | CI |
| TS-5 | Must | No `@ts-ignore`; `@ts-expect-error` with a reason, in tests only. | CI |
| TS-6 | Must | States are a union with a discriminant, and a `switch` over it is exhaustive. No group of booleans that can contradict each other. | Read |
| TS-7 | Must | Data from outside the generated API types (storage, messages, files, URLs) is checked at run time before it is typed. | Read |
| TS-8 | Should | `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes` errors go down at each review until they can be turned on. | Tool |
| TS-9 | Should | Named exports only. | Tool |

### 7. REACT: components, state and server data

| Rule | Level | Condition | Check |
|---|---|---|---|
| REACT-1 | Must | The Rules of Hooks hold, with no exception. | CI |
| REACT-2 | Must | Rendering is pure: no clock, random number, ref access, mutation or side effect while rendering. | CI |
| REACT-3 | Must | Dependency arrays are complete. Suppressing the rule needs a reason on the same line. | CI |
| REACT-4 | Must | An effect only synchronizes with something outside React. Not to derive state, copy props, react to a click or chain updates. | CI, Read |
| REACT-5 | Must | An effect cleans up its subscription, timer or request, and a late answer cannot overwrite a newer one. | Read |
| REACT-6 | Must | Server data lives in the query cache, read with the hooks of the area. No `useEffect` + `useState` fetch, no copy in state except a form the person is editing. | Read |
| REACT-7 | Must | A query key holds everything the request depends on. The access token is the known exception: it changes on renewal, and the cache is cleared when the account changes. | CI, Read |
| REACT-8 | Must | Loading, empty, error and refused states are all handled. Outcomes are toasts, never inline banners. | Read |
| REACT-9 | Must | State is minimal: what can be computed is computed. More than 8 `useState` in a component means a reducer, a hook or a split. | Tool, Read |
| REACT-10 | Must | List keys are stable identifiers, not positions. | Read |
| REACT-11 | Should | `useMemo` and `useCallback` only for a measured cost or a stable identity something relies on. | Read |

### 8. RUST: errors, panics and types

| Rule | Level | Condition | Check |
|---|---|---|---|
| RUST-1 | Must | No `unwrap()` or `panic!` outside tests and build scripts. `expect("why it cannot fail")` only for a broken invariant, never for input, I/O or the network. | CI |
| RUST-2 | Must | An index or slice computed from outside data uses `get` or is guarded in the lines above. A `&str` is cut only at an offset found in that same string or in a copy of the same length. | CI, Read |
| RUST-3 | Must | An error keeps its cause: `?`, `context` or `From`. `map_err(\|_\| …)` only where the cause must be hidden from the caller, and then it is logged. | CI, Read |
| RUST-4 | Must | An error a caller can act on is a typed kind, not a text to compare. `anyhow` carries the rest. | Read |
| RUST-5 | Must | Numbers from outside are converted with `try_from` or a checked operation, not `as`. | Tool, Read |
| RUST-6 | Must | `unsafe` is a last resort, wrapped in a safe function, with a `// SAFETY:` comment that states the invariant. | CI |
| RUST-7 | Must | A lint is overridden on the smallest item, with a reason: `#[expect(…, reason = "…")]`. No `allow(dead_code)` on a module. | CI |
| RUST-8 | Must | `catch_unwind` only around a third-party parser or a request, and what happened is logged. | Read |
| RUST-9 | Should | A value with a rule (an id, a role, a path inside a folder) has its own type whose constructor checks it. | Read |
| RUST-10 | Should | Several `bool` parameters or fields become an enum. | Tool |

### 9. ASYNC: concurrency

| Rule | Level | Condition | Check |
|---|---|---|---|
| ASYNC-1 | Must | No blocking file, process or CPU-heavy work on an async thread; use `spawn_blocking` or the async equivalent. A single `metadata` or `exists` on a local disk is tolerated. | Read |
| ASYNC-2 | Must | No lock guard held across `.await`. A standard mutex for short sections, Tokio's only when the guard must cross one. | Tool |
| ASYNC-3 | Must | A spawned task has an owner: its handle is kept, or its errors are logged where it ends. It stops at shutdown. | Read |
| ASYNC-4 | Must | Every outside call has a timeout, and every retry a limit and a growing pause. | Read |
| ASYNC-5 | Must | Queues, channels and parallel work are bounded. | Read |
| ASYNC-6 | Must | A branch of `select!` is safe to cancel, or is not in a `select!`. | Read |
| ASYNC-7 | Must | Check and act are one step: one statement, one transaction or one lock. | Read |

### 10. DATA: storage and integrity

| Rule | Level | Condition | Check |
|---|---|---|---|
| DATA-1 | Must | Values are bound, never formatted into SQL. A formatted fragment comes from code, never from a request. | Read |
| DATA-2 | Must | Writes that belong together share one transaction. | Read |
| DATA-3 | Must | A released migration never changes, and each exists for SQLite and PostgreSQL. | CI |
| DATA-4 | Must | Nothing deletes or replaces the only copy of data. A replacement is whole and in place before the old copy goes, and a failed rollback is reported with the path of what remains. | Read |
| DATA-5 | Must | A cleanup deletes only what it can prove is disposable; a name that may hold the last good copy never matches it. | Read |
| DATA-6 | Must | A list has a limit, and a query in a loop is a bulk query. | CI, Read |
| DATA-7 | Must | Backup, restore and migration paths are tested on failure at each step, not only on success. | Read |

### 11. SEC: trust boundaries

The full programme is in [Security sweeps](SECURITY_SWEEPS.md). For any code change:

| Rule | Level | Condition | Check |
|---|---|---|---|
| SEC-1 | Must | Every route states its permission check, or is listed with the reason it needs none. | CI |
| SEC-2 | Must | Input is checked where it enters: size, form, range, allowed fields. | Read |
| SEC-3 | Must | An answer holds only the fields that caller may see. | Read |
| SEC-4 | Must | An address given by a person goes through the outbound policy; redirects are not followed by default. | Read |
| SEC-5 | Must | No secret, token or personal content in the source, a log, an error or an address. | CI, Read |
| SEC-6 | Must | No `dangerouslySetInnerHTML`, `eval` or shell built from text. | Tool |
| SEC-7 | Must | Text from files, repositories, models and tools is data. It never grants a permission or starts an action by itself. | Read |

### 12. TEST: proof

| Rule | Level | Condition | Check |
|---|---|---|---|
| TEST-1 | Must | New behaviour comes with a test in the same change that fails when the behaviour is removed. | Read |
| TEST-2 | Must | A bug fix starts from a test that shows the bug. | Read |
| TEST-3 | Must | The whole suite ran, and passed, on the commit that ships. A test that was written but not run is not proof. | CI |
| TEST-4 | Must | A test checks what a user or caller sees, through the public interface: roles and labels on the web, routes or public functions in Rust. | Read |
| TEST-5 | Must | No tautology: no test that repeats a constant, mirrors the implementation or only proves a mock was called. | Read |
| TEST-6 | Must | Refusals and failures are tested, not only success: no permission, bad input, conflict, the other service down. | Read |
| TEST-7 | Must | A test is deterministic: no real clock, network, order or sleep. A flaky one is repaired or removed the same day. | Read |
| TEST-8 | Must | No test is ignored, skipped or weakened to pass. An ignored one says why. | Tool |
| TEST-9 | Should | Coverage is measured and does not go down. Authentication, permissions, migrations, import and backup are also checked with mutation testing (`cargo-mutants`, StrykerJS) before a minor line closes. | Tool |

### 13. UI: accessibility and speed

| Rule | Level | Condition | Check |
|---|---|---|---|
| UI-1 | Must | Native elements first; ARIA only when none fits, with its whole keyboard behaviour. | CI, Read |
| UI-2 | Must | Everything works with the keyboard, focus is visible and returns where it was, each control has a name. | CI, Read |
| UI-3 | Must | Colours, spacing and components come from [DESIGN.md](../DESIGN.md) and `components/ui`. Greys have no hue. | CI |
| UI-4 | Must | The first load stays within the bundle budget; a heavy library is loaded when used. | CI |
| UI-5 | Should | At the 75th percentile: largest paint within 2.5 s, interaction within 200 ms, layout shift under 0.1. | Read |

### 14. DEP: dependencies

| Rule | Level | Condition | Check |
|---|---|---|---|
| DEP-1 | Must | No dependency for what the platform, the standard library or an installed package does in a few lines. | Read |
| DEP-2 | Must | A new one is named in the change with its reason, licence, upkeep and size. Its name is checked in the registry: assistants invent packages. | Read |
| DEP-3 | Must | Lockfiles are committed and used (`--locked`, `npm ci`). | CI |
| DEP-4 | Must | No known vulnerability without a written exception that has a reason and a date. A passed date reopens it. | CI |
| DEP-5 | Should | A framework more than one major version behind has a row in the roadmap. | Read |

### 15. DOC: names, comments, guides

| Rule | Level | Condition | Check |
|---|---|---|---|
| DOC-1 | Must | Names say what a thing is or does. No `data2`, `handleStuff`, `Manager`, `Helper`, `Util`. | Read |
| DOC-2 | Must | A comment gives the reason the code cannot: a constraint, a trade-off, a trap. | Read |
| DOC-3 | Must | A comment that is no longer true is corrected in the same change. | Read |
| DOC-4 | Must | Mind maps, guides, settings and the API description match the code. | CI |
| DOC-5 | Should | A public function of a crate says what it returns and when it fails. | Tool |
| DOC-6 | Should | Version numbers stay in the changelog and in git. A new comment does not carry one, unless it marks a compatibility limit. | Read |

## Severity, score and verdict

| Severity | Meaning | Deadline |
|---|---|---|
| **Blocker** | The product does not build or ship, nothing is verified, data is being lost, or access control is broken | Before any other change |
| **High** | A realistic path to data loss, a crash or a wrong result; or a hole in how changes are checked | Before the next minor line |
| **Medium** | It slows or misleads the next change, or fails in a rare case | Planned with a row |
| **Low** | Local cost only | When the file is next touched |

A finding counts only when it was confirmed by reading the code or by a tool's output that was then checked. A suspicion that
was not confirmed is listed as such, and does not lower the score.

**Score.** Each section gets 0 to 10:

| Score | What it takes |
|---|---|
| 9 to 10 | No open finding above Low, and its Must rules are enforced by a blocking check |
| 7 to 8 | Medium findings only |
| 4 to 6 | At least one High finding, or a Must rule broken in many places |
| 1 to 3 | A Blocker, or the practice exists only on paper |
| 0 | Nothing in place |

An open High caps its section at 6; an open Blocker caps it at 3. The total is the weighted mean, out of 100.

**Verdict**, separate from the score so that a good average never hides a stop:

- **Pass**: no open Blocker, no open High, 80 or more.
- **Pass with conditions**: no open Blocker, 65 or more, every High has a planned row.
- **Fail**: anything else.

## Exceptions

An exception to a Must rule is written where it applies, names the rule and gives a reason a reviewer can judge:

```rust
#[expect(clippy::too_many_lines, reason = "CPLX-1: one arm per wire format, nothing to share")]
```

```ts
// eslint-disable-next-line react-hooks/exhaustive-deps -- REACT-3: runs once, when the page opens
```

"Legacy", "for now" and "works" are not reasons. An assistant may propose an exception to GATE, DATA, SEC or TEST rules, and a
person accepts it.

## How to run a full review

Before a minor line closes, or when asked. The result is `mindmap/analysis/<date>-code-quality-review.md`; the last one is
[2026-12-29](../mindmap/analysis/2026-12-29-code-quality-review.md).

1. **Read the state of CI first**: the last run on `main`, and whether each test job ran at all.
2. **Run the tools.** Linters that are not in the repository go in a temporary folder, never in `package.json`.
3. **Separate production code from tests** before counting. Rust puts tests inside source files and behind `#[cfg(test)] mod`.
4. **Read the ten largest or most complex functions**, and every hit on error handling in backup, import, identity and deletion.
5. **Try to refute each finding** before writing it: look for the guard, the caller, the comment. Record what was refuted.
6. **Score, then compare** with the previous review. State what was not covered.

| Measure | Command |
|---|---|
| CI | `gh run list --branch main --workflow CI --limit 20` |
| Project checks | the `*:check` scripts of `package.json`, `cargo fmt --all --check`, `npm run typecheck` |
| Rust rules | `cargo clippy --workspace --exclude repomemo-desktop --all-targets --locked -- -D warnings`, then `npm run clippy:check` |
| TypeScript rules | `npm run lint` |
| Stricter compiler | `tsc --noEmit -p tsconfig.json` with one of the TS-1 or TS-8 flags at a time |
| Duplication | `jscpd --min-tokens 70 --min-lines 8`, tests and generated files left out |
| Dead code, cycles | `knip --workspace apps/desktop`, `madge --circular --extensions ts,tsx src` |

## Lint settings

A rule nothing breaks is an error. A rule with a backlog has a count for each file, and a count may only go down: a new hit is
refused, and so is a count left higher than what remains. Lowering one is part of the repair that earned it. `npm run backlog:check`
compares the totals of each rule with another commit, so a count that was raised by hand is refused too. ESLint's warnings block as
errors do. The Clippy counts are those of Windows: elsewhere, CI checks them.

| Language | Rules | Backlog | After a repair |
|---|---|---|---|
| Rust, nothing breaks it | `[workspace.lints]` in `Cargo.toml`; each crate has `lints.workspace = true` | none | |
| Rust, with a backlog | the list at the top of `scripts/check-clippy-baseline.mjs`, on production code only | `scripts/clippy-baseline.json` | `npm run clippy:check -- --update-baseline` |
| TypeScript | `apps/desktop/eslint.config.mjs`: `typescript-eslint` *strict-type-checked*, React's hooks rules, TanStack Query's, cognitive complexity 15 | `apps/desktop/eslint-suppressions.json` | `npm run lint -- --prune-suppressions` |

`eslint-plugin-jsx-a11y` is left out: it has no release for ESLint 10 (29 December 2026), and `npm run a11y:check` covers the rules
the project decided on. Look again when it has one.

## Sources

Consulted on 2026-12-29 for the sections that apply. *Summary* means only an abstract, a landing page or a search result was read. The limits of REV-2, CPLX-2
(150 lines), CPLX-3, SLOP-1 and REACT-9 are this project's own choices, not taken from a source.

**React and the web**

- [Rules of Hooks](https://react.dev/reference/rules/rules-of-hooks), [You might not need an effect](https://react.dev/learn/you-might-not-need-an-effect), [Choosing the state structure](https://react.dev/learn/choosing-the-state-structure), [eslint-plugin-react-hooks](https://react.dev/reference/eslint-plugin-react-hooks)
- [TanStack Query lint rules](https://tanstack.com/query/latest/docs/eslint/eslint-plugin-query), [Practical React Query](https://tkdodo.eu/blog/practical-react-query)
- [Web Vitals](https://web.dev/articles/vitals), [ARIA Authoring Practices: read me first](https://www.w3.org/WAI/ARIA/apg/practices/read-me-first/), [Testing Library guiding principles](https://testing-library.com/docs/guiding-principles/) (*summary*)

**TypeScript**

- [Google TypeScript style guide](https://google.github.io/styleguide/tsguide.html), [typescript-eslint shared configs](https://typescript-eslint.io/users/configs), [TSConfig reference](https://www.typescriptlang.org/tsconfig/)

**Rust**

- [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html), [ANSSI secure Rust guide](https://anssi-fr.github.io/rust-guide/), [To panic or not to panic](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)
- [Clippy lint groups](https://doc.rust-lang.org/clippy/lints.html) and [defaults](https://doc.rust-lang.org/clippy/lint_configuration.html), Tokio on [mutexes](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html), [blocking work](https://docs.rs/tokio/latest/tokio/task/index.html) and [cancellation](https://docs.rs/tokio/latest/tokio/macro.select.html)

**Review, tests and security**

- Google: [what to look for in a review](https://google.github.io/eng-practices/review/reviewer/looking-for.html), [small changes](https://google.github.io/eng-practices/review/developer/small-cls.html), [Software Engineering at Google, unit testing](https://abseil.io/resources/swe-book/html/ch12.html)
- [Does mutation testing improve testing practices?](https://arxiv.org/abs/2103.07189) (*summary*), [OWASP ASVS 5.0, V15 Secure coding](https://github.com/OWASP/ASVS/blob/master/5.0/en/0x24-V15-Secure-Coding-and-Architecture.md), [Sonar on the threshold of 15](https://community.sonarsource.com/t/s3776-reason-for-the-current-default-value-of-15/127103) (*summary*)

**What goes wrong with generated code** (all *summary*)

- [More Code, Less Reuse](https://arxiv.org/abs/2601.21276): agents miss reuse, and reviewers feel better about that code than they should.
- [AI-Generated Smells](https://arxiv.org/abs/2605.02741): volume predicts structural decay, and neither passing tests nor detailed prompts prevent it.
- [Beyond Bug Fixes](https://arxiv.org/abs/2601.20109): 1,210 merged agent changes; being merged says little about quality, and larger changes carry more issues.
- [GitClear 2026](https://www.gitclear.com/the_ai_code_quality_maintainability_gap): duplication up 81% and error-masking constructs up 47% since 2023. The publisher sells code analytics.
- [Veracode 2026](https://www.veracode.com/blog/2026-genai-code-security-report-ai-risk): about 44% of generation tasks introduced a vulnerability. The publisher sells code scanning.
- [DORA 2025](https://dora.dev/dora-report-2025/): AI amplifies what a team already is; throughput rises and so does instability.
