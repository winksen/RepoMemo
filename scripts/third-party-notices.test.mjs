import assert from "node:assert/strict";
import { test } from "node:test";
import { allowedLicences, isAllowed, linkedCrates, mayShip, productionPackages, render } from "./third-party-notices.mjs";

const allowed = new Set(["MIT", "Apache-2.0", "Unicode-3.0"]);

test("the list is deny.toml's", () => {
  const list = allowedLicences('[bans]\nallow = ["x"]\n\n[licenses]\nversion = 2\nallow = [\n  "MIT",\n  "ISC",\n]\n\n[sources]\n');
  assert.deepEqual([...list], ["MIT", "ISC"]);
});

test("a choice needs one allowed side, a sum needs both", () => {
  assert.ok(isAllowed("MIT OR GPL-3.0", allowed));
  assert.ok(isAllowed("MIT/Apache-2.0", allowed));
  assert.ok(isAllowed("(MIT OR GPL-3.0) AND Unicode-3.0", allowed));
  assert.ok(isAllowed("Apache-2.0 WITH LLVM-exception", allowed));
  assert.ok(!isAllowed("MIT AND GPL-3.0", allowed));
  assert.ok(!isAllowed("GPL-3.0", allowed));
  assert.ok(!isAllowed("", allowed));
});

test("only the named fonts may use the font licence", () => {
  assert.ok(mayShip({ kind: "npm", name: "@fontsource/jetbrains-mono", licence: "OFL-1.1" }, allowed));
  assert.ok(!mayShip({ kind: "npm", name: "another-font", licence: "OFL-1.1" }, allowed));
});

test("only what is linked into the shipped programs is listed", () => {
  const dependency = (pkg, kind = null) => ({ pkg, dep_kinds: [{ kind }] });
  const metadata = {
    workspace_members: ["server"],
    packages: [{ id: "server", name: "repomemo-server" }, { id: "used", name: "used" }, { id: "tests", name: "tests" }],
    resolve: { nodes: [{ id: "server", deps: [dependency("used"), dependency("tests", "dev")] }] },
  };
  assert.deepEqual(linkedCrates(metadata).map((item) => item.name), ["used"]);
});

test("packages for development only are left out", () => {
  const lock = { packages: { "": {}, "node_modules/react": { version: "1.0.0", license: "MIT" }, "node_modules/vite": { version: "2.0.0", dev: true } } };
  assert.deepEqual(productionPackages(lock).map((item) => item.name), ["react"]);
});

test("a licence text is written once with everything it covers", () => {
  const text = render([
    { kind: "npm", name: "b", version: "1", licence: "MIT", texts: ["same words"] },
    { kind: "npm", name: "a", version: "1", licence: "MIT", texts: ["same words"] },
  ]);
  assert.equal(text.match(/same words/g).length, 1);
  assert.match(text, /### a 1, b 1/);
});
