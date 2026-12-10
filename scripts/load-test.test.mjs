import assert from "node:assert/strict";
import { test } from "node:test";
import { SCENARIOS, document, percentile, pick, report } from "./load-test.mjs";

test("a document is the same every time and has a section a passage", () => {
  assert.equal(document(7), document(7));
  assert.notEqual(document(7), document(8));
  assert.equal(document(1).match(/^## /gm).length, 50);
});

test("percentiles are values that were measured", () => {
  const times = Array.from({ length: 100 }, (_, index) => index + 1);
  assert.equal(percentile(times, 0.5), 50);
  assert.equal(percentile(times, 0.95), 95);
  assert.equal(percentile([], 0.5), null);
});

test("every scenario is picked, in proportion", () => {
  assert.equal(pick(0), SCENARIOS[0].name);
  assert.equal(pick(0.999999), SCENARIOS.at(-1).name);
});

test("a row says how many answered and how many failed", () => {
  const row = report(50, new Map([["Search", { times: [10, 20], errors: 1 }]]));
  assert.equal(row, "| Search | 50 | 2 | 10 ms | 20 ms | 1 |");
});
