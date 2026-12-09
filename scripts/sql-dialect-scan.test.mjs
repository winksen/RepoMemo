import assert from "node:assert/strict";
import { test } from "node:test";
import { boolDecodes, scanText, toMarkdown } from "./sql-dialect-scan.mjs";

const sample = `
let rows = sqlx::query("SELECT json_extract(settings_json, '$.a') FROM t WHERE name = ?1 COLLATE NOCASE").bind(x);
sqlx::query("INSERT OR IGNORE INTO t (a) VALUES (?1)").execute(p);
sqlx::query("INSERT OR REPLACE INTO u (a) VALUES (?1)").execute(p);
enabled: row.get::<i64, _>("enabled") != 0,
let on: bool = row.get("flag");
let pair: Vec<(i64, bool)> = sqlx::query_as("SELECT version, success FROM m");
`;

test("counts the constructs that tie a module to SQLite", () => {
  const { counts } = scanText(sample);
  assert.equal(counts.json_extract, 1);
  assert.equal(counts["COLLATE NOCASE"], 1);
  assert.equal(counts["INSERT OR IGNORE"], 1);
  assert.equal(counts["INSERT OR REPLACE"], 1);
  assert.equal(counts.queries, 4);
  assert.equal(counts["numbered ?N"], 3);
});

test("lists the columns read as booleans, whichever way they are decoded", () => {
  const found = boolDecodes(sample);
  assert.deepEqual(found.map((entry) => entry.column), ["enabled", "flag", null]);
});

test("a function signature that mentions bool is not a decode", () => {
  assert.equal(boolDecodes("pub async fn claim(&self, exempt: bool) -> Result<bool> {").length, 0);
});

test("the markdown has a total row and the boolean list", () => {
  const text = toMarkdown([{ name: "a.rs", lines: 3, ...scanText(sample) }]);
  assert.match(text, /\| \*\*Total\*\* \|/);
  assert.match(text, /### Columns read as booleans \(3\)/);
});
