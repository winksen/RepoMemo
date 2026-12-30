import assert from "node:assert/strict";
import { test } from "node:test";
import { grown } from "./check-lint-backlog.mjs";

test("fewer hits pass, and so do hits that moved to another file", () => {
  assert.deepEqual(grown({ "a.rs": { panic: 3 } }, { "a.rs": { panic: 1 }, "b.rs": { panic: 1 } }, false), []);
  assert.deepEqual(grown({ "a.ts": { eqeqeq: { count: 2 } } }, { "b.ts": { eqeqeq: { count: 2 } } }, false), []);
});

test("one more hit of a rule is refused, whatever else went down", () => {
  const problems = grown({ "a.rs": { panic: 1, unwrap_used: 9 } }, { "a.rs": { panic: 2 } }, true);
  assert.deepEqual(problems, ["panic: 2 hits, 1 before"]);
});

test("a rule starts with a backlog only when the linter's rules changed", () => {
  const now = { "a.ts": { "no-new": { count: 4 } } };
  assert.equal(grown({}, now, false).length, 1);
  assert.deepEqual(grown({}, now, true), []);
});
