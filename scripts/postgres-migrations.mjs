// The PostgreSQL half of `npm run migrations:check` (V0.11.167, ADR 0011).
//
// `crates/storage/migrations/postgres/` holds a baseline (`0001_baseline.sql`, the SQLite schema after migration BASELINE_THROUGH) and
// then one file for every later SQLite migration, with the same number. This module fails when
//   - a released PostgreSQL file is changed, removed or missing from `migrations/postgres.lock` (the same rule as SQLite's lock);
//   - a SQLite migration numbered after the baseline has no PostgreSQL file of its number;
//   - the two sets, applied in order, leave a table with different column names (names only, never types).
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** The SQLite migration the baseline already holds. */
export const BASELINE_THROUGH = 115;

const sha256 = (path) => createHash("sha256").update(readFileSync(path, "utf8").replace(/\r\n/g, "\n")).digest("hex");
const sqlFiles = (directory) => (existsSync(directory) ? readdirSync(directory).filter((name) => name.endsWith(".sql")).sort() : []);
// The search tables have no PostgreSQL twin: it searches through a generated column of `chunks` and a view, `search_names`.
const isFts = (name) => /(^|_)fts(_|$)/.test(name) || name === "search_names" || /^chunks_(ai|ad|au)$/.test(name) || name.startsWith("sqlite_");

/** The text of `sql` without comments. */
const stripComments = (sql) => sql.replace(/--[^\n]*/g, "").replace(/\/\*[\s\S]*?\*\//g, "");

/** `body` split at its top-level commas. */
function splitTop(body) {
  const parts = [];
  let depth = 0; let quote = null; let current = "";
  for (const character of body) {
    if (quote) { current += character; if (character === quote) quote = null; continue; }
    if (character === "'" || character === '"') { quote = character; current += character; continue; }
    if (character === "(") depth += 1;
    if (character === ")") depth -= 1;
    if (character === "," && depth === 0) { parts.push(current); current = ""; continue; }
    current += character;
  }
  if (current.trim()) parts.push(current);
  return parts;
}

const CONSTRAINT_START = /^(PRIMARY|UNIQUE|FOREIGN|CHECK|CONSTRAINT|EXCLUDE)\b/i;

/** The column names of every table that a PostgreSQL migration set leaves, read from its CREATE and ALTER statements. */
export function postgresColumns(files) {
  const tables = new Map();
  for (const text of files) {
    const sql = stripComments(text);
    for (const statement of sql.split(/;\s*(?:\n|$)/)) {
      const create = /^\s*CREATE TABLE (?:IF NOT EXISTS )?"?(\w+)"?\s*\(([\s\S]*)\)\s*$/i.exec(statement);
      if (create) {
        const columns = new Set();
        for (const item of splitTop(create[2])) {
          const trimmed = item.trim();
          if (!trimmed || CONSTRAINT_START.test(trimmed)) continue;
          columns.add(/^"?(\w+)"?/.exec(trimmed)[1]);
        }
        tables.set(create[1], columns);
        continue;
      }
      const alter = /^\s*ALTER TABLE (?:IF EXISTS )?(?:ONLY )?"?(\w+)"?\s+([\s\S]*)$/i.exec(statement);
      if (!alter) continue;
      const [, table, rest] = alter;
      const rename = /^RENAME TO "?(\w+)"?\s*$/i.exec(rest.trim());
      if (rename && tables.has(table)) { tables.set(rename[1], tables.get(table)); tables.delete(table); continue; }
      for (const action of splitTop(rest)) {
        const text = action.trim();
        const columns = tables.get(table);
        if (!columns) continue;
        const add = /^ADD (?:COLUMN )?(?:IF NOT EXISTS )?"?(\w+)"?/i.exec(text);
        if (add && !CONSTRAINT_START.test(text.replace(/^ADD\s+/i, ""))) columns.add(add[1]);
        const drop = /^DROP COLUMN (?:IF EXISTS )?"?(\w+)"?/i.exec(text);
        if (drop) columns.delete(drop[1]);
        const move = /^RENAME COLUMN "?(\w+)"? TO "?(\w+)"?/i.exec(text);
        if (move) { columns.delete(move[1]); columns.add(move[2]); }
      }
    }
  }
  return tables;
}

/** The column names of every table that the SQLite migrations leave, read from a real in-memory database. */
export async function sqliteColumns(texts) {
  const { DatabaseSync } = await import("node:sqlite");
  const db = new DatabaseSync(":memory:");
  for (const text of texts) db.exec(text);
  const tables = new Map();
  for (const { name } of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").all()) {
    if (isFts(name)) continue;
    tables.set(name, new Set(db.prepare(`PRAGMA table_info("${name}")`).all().map((column) => column.name)));
  }
  db.close();
  return tables;
}

/** Every difference between two table maps, as sentences. */
export function compareColumns(sqlite, postgres) {
  const problems = [];
  for (const [table, columns] of sqlite) {
    const other = postgres.get(table);
    if (!other) { problems.push(`table ${table} is in the SQLite migrations but not in the PostgreSQL ones`); continue; }
    for (const column of columns) if (!other.has(column)) problems.push(`column ${table}.${column} is in SQLite but not in PostgreSQL`);
    for (const column of other) if (!columns.has(column) && !(table === "chunks" && column === "words")) problems.push(`column ${table}.${column} is in PostgreSQL but not in SQLite`);
  }
  for (const table of postgres.keys()) if (!sqlite.has(table)) problems.push(`table ${table} is in the PostgreSQL migrations but not in the SQLite ones`);
  return problems;
}

/**
 * Every problem of the PostgreSQL set. `sqliteDirectory` and `postgresDirectory` hold the two sets; `lockText` is the text of
 * `postgres.lock` (lines of `release  name  sha256`).
 */
export async function postgresProblems({ sqliteDirectory, postgresDirectory, lockText, baselineThrough = BASELINE_THROUGH }) {
  const problems = [];
  const sqlite = sqlFiles(sqliteDirectory);
  const postgres = sqlFiles(postgresDirectory);
  const locked = new Map();
  for (const line of lockText.split(/\r?\n/)) {
    if (!line.trim() || line.startsWith("#")) continue;
    const [release, name, hash] = line.trim().split(/\s+/);
    locked.set(name, { release, hash });
  }
  for (const [name, entry] of locked) {
    if (!postgres.includes(name)) problems.push(`postgres/${name} (released in ${entry.release}) is gone; a released migration is never removed or renamed`);
    else if (sha256(join(postgresDirectory, name)) !== entry.hash) problems.push(`postgres/${name} (released in ${entry.release}) was changed; a released migration is never edited: put the change in a new migration`);
  }
  for (const name of postgres) if (!locked.has(name)) problems.push(`postgres/${name} is not in postgres.lock: run node scripts/check-migrations.mjs --lock to record it`);
  const numbers = new Set(postgres.map((name) => Number.parseInt(name, 10)));
  for (const name of sqlite) {
    const number = Number.parseInt(name, 10);
    if (number > baselineThrough && !numbers.has(number)) problems.push(`${name} has no PostgreSQL migration numbered ${String(number).padStart(4, "0")} in migrations/postgres`);
  }
  if (postgres.length && !problems.some((problem) => problem.includes("has no PostgreSQL migration"))) {
    const difference = compareColumns(await sqliteColumns(sqlite.map((name) => readFileSync(join(sqliteDirectory, name), "utf8"))), postgresColumns(postgres.map((name) => readFileSync(join(postgresDirectory, name), "utf8"))));
    problems.push(...difference.map((line) => `the two migration sets differ: ${line}`));
  }
  return problems;
}
