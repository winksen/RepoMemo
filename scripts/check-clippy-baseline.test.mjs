import assert from "node:assert/strict";
import { test } from "node:test";
import { differences } from "./check-clippy-baseline.mjs";

test("the same counts pass", () => {
  assert.deepEqual(differences({ "a.rs": { panic: 2 } }, { "a.rs": { panic: 2 } }), []);
});

test("one more, or a first one in a new file, is refused", () => {
  assert.equal(differences({ "a.rs": { panic: 3 }, "b.rs": { unwrap_used: 1 } }, { "a.rs": { panic: 2 } }).length, 2);
});

test("a repair must be taken off the list, so it cannot come back", () => {
  const [problem] = differences({}, { "a.rs": { panic: 2 } });
  assert.match(problem, /only 0 .* left of 2/);
});
