// node --test scripts/check-bundle.test.mjs  (npm run bundle:test)
import assert from "node:assert/strict";
import { test } from "node:test";
import { firstLoadFiles, judge } from "./check-bundle.mjs";

const manifest = {
  "index.html": { file: "assets/index.js", isEntry: true, css: ["assets/index.css"], imports: ["_vendor.js"], dynamicImports: ["src/web/CairnPage.tsx"] },
  "_vendor.js": { file: "assets/vendor.js", imports: [] },
  "src/web/CairnPage.tsx": { file: "assets/cairn.js", css: ["assets/cairn.css"] },
};

test("the first load is the entry, its static imports and their stylesheets, not what is loaded on demand", () => {
  assert.deepEqual(firstLoadFiles(manifest), ["assets/index.css", "assets/index.js", "assets/vendor.js"]);
});

test("a size passes up to the budget plus 5% and fails past it", () => {
  assert.equal(judge(105, 100).ok, true);
  assert.equal(judge(106, 100).ok, false);
  assert.equal(judge(1_000_000, null).ok, true);
});
