#!/usr/bin/env node
// Keeps the words of the web client short (track BP, decision D8):
//
//   - the literal text of an element with `shared-muted-copy`, `rm-field-hint`, `rm-panel-heading-description`,
//     `rm-dialog-description` or `rm-checkbox-description`, and of a `description=` or `hint=` string prop, is at most
//     120 characters (a `{...}` part is left out: only the literal parts are measured, no code is evaluated);
//   - no `Successfully`, `AI-powered`, `magic`, `seamless` or `effortless` in a string, no `!` at the end of a toast, and no
//     `Sparkle` icon import.
//
// What the tree already did before this rule is listed in `scripts/words-owed.json`, each entry with the row that fixes it.
// The check passes while every offender is owed, and fails for a new offender and for an owed entry that is gone (remove it,
// so the list only shrinks). An entry is found by its `file:line`, or by its file and the start of its text when a line moved.
//
//   node scripts/check-words.mjs                        (npm run words:check)
//   node scripts/check-words.mjs --update-owed          rewrite the list from what is there now
//   node scripts/check-words.mjs --dir <folder> --owed <file>     check another folder (the tests do)
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const option = (name) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const srcDir = option("--dir") ?? join(root, "apps", "desktop", "src");
const owedPath = option("--owed") ?? join(root, "scripts", "words-owed.json");
const updateOwed = args.includes("--update-owed");

export const LIMIT = 120;
const CLASSES = ["shared-muted-copy", "rm-field-hint", "rm-panel-heading-description", "rm-dialog-description", "rm-checkbox-description"];
const BANNED = [/\bSuccessfully\b/i, /\bAI-powered\b/i, /\bmagic(al)?\b/i, /\bseamless(ly)?\b/i, /\beffortless(ly)?\b/i];

function* sources(directory) {
  for (const entry of readdirSync(directory)) {
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) {
      if (entry === "test" || entry === "generated" || entry === "node_modules") continue;
      yield* sources(path);
    } else if (entry.endsWith(".tsx")) yield path;
  }
}

const lineOf = (text, index) => text.slice(0, index).split("\n").length;
/** The literal text of a piece of JSX: expressions in braces left out, white space folded. */
const literal = (text) => text.replace(/\{[^{}]*(\{[^{}]*\}[^{}]*)*\}/g, " ").replace(/&[a-z]+;/g, " ").replace(/\s+/g, " ").trim();

/** Every offender of one file's text: `{ line, text, kind }`. */
export function offenders(text) {
  const found = [];
  const add = (index, value, kind) => found.push({ line: lineOf(text, index), text: value, kind });
  const classPattern = new RegExp(`className="[^"]*\\b(?:${CLASSES.join("|")})\\b[^"]*"[^>]*>([^<]*)`, "g");
  for (const match of text.matchAll(classPattern)) {
    const words = literal(match[1]);
    if (words.length > LIMIT) add(match.index, words, `${words.length} characters`);
  }
  for (const match of text.matchAll(/\b(?:description|hint)=(?:"([^"]*)"|\{`([^`]*)`\}|\{"([^"]*)"\})/g)) {
    const words = literal(match[1] ?? match[2] ?? match[3] ?? "");
    if (words.length > LIMIT) add(match.index, words, `${words.length} characters`);
  }
  const lines = text.split("\n");
  lines.forEach((line, index) => {
    const code = line.trim();
    if (code.startsWith("//") || code.startsWith("*") || code.startsWith("/*")) return;
    for (const word of BANNED) {
      const match = line.match(new RegExp(`(["\`'>])[^"\`'<]*${word.source}`, "i"));
      if (match) found.push({ line: index + 1, text: code.slice(0, 80), kind: "banned word" });
    }
    if (/showToast\(\s*"[a-z]+"\s*,\s*(?:"[^"]*!"|`[^`]*!`)/.test(line)) found.push({ line: index + 1, text: code.slice(0, 80), kind: "toast ends with !" });
    if (/import\b[^;]*\bSparkle\b[^;]*from "@phosphor-icons\/react"/.test(line)) found.push({ line: index + 1, text: code.slice(0, 80), kind: "Sparkle icon" });
  });
  return found;
}

/** The row that fixes an offender in a file: V0.11.152 to V0.11.154 by where the file is. */
export function rowFor(file) {
  if (/^(web\/workspace\/|components\/Workspace[^/]*\.tsx|components\/ConnectorsPanel\.tsx|components\/AiSettingsGroup\.tsx|components\/AiPolicySettings\.tsx|components\/UpkeepSetting\.tsx|web\/settings\/)/.test(file)) return "V0.11.152";
  if (/^(web\/cairn-admin\/|web\/system\/|web\/Organization[^/]*\.tsx|components\/OrganizationTemplatesPanel\.tsx|components\/IdentitySettings\.tsx|components\/MailSettingsPanel\.tsx|components\/PlatformSetup\.tsx|components\/SystemConsole\.tsx)/.test(file)) return "V0.11.153";
  return "V0.11.154";
}

export function scan(directory) {
  const all = [];
  for (const path of sources(directory)) {
    const file = relative(directory, path).split("\\").join("/");
    for (const found of offenders(readFileSync(path, "utf8"))) all.push({ file, ...found });
  }
  return all;
}

export function check(all, owedFile) {
  const owed = owedFile?.owed ?? {};
  const used = new Set();
  const problems = [];
  for (const found of all) {
    const key = `${found.file}:${found.line}`;
    const direct = owed[key];
    const moved = direct ? null : Object.entries(owed).find(([otherKey, entry]) => !used.has(otherKey) && otherKey.startsWith(`${found.file}:`) && entry.text === found.text.slice(0, 60));
    const hit = direct ? key : moved?.[0];
    if (hit) used.add(hit);
    else problems.push(`${key}: ${found.kind}: ${found.text.slice(0, 90)}`);
  }
  for (const key of Object.keys(owed)) if (!used.has(key)) problems.push(`${key}: owed but no longer an offender (remove it from words-owed.json)`);
  return problems;
}

function main() {
  const all = scan(srcDir);
  if (updateOwed) {
    const owed = {};
    for (const found of all) owed[`${found.file}:${found.line}`] = { row: found.kind === "Sparkle icon" ? "V0.11.157" : found.kind === "toast ends with !" ? "V0.11.155" : rowFor(found.file), text: found.text.slice(0, 60) };
    writeFileSync(owedPath, `${JSON.stringify({ owed }, null, 2)}\n`);
    console.log(`words:check wrote ${all.length} owed entries to ${relative(root, owedPath)}`);
    return;
  }
  const owedFile = existsSync(owedPath) ? JSON.parse(readFileSync(owedPath, "utf8")) : { owed: {} };
  const problems = check(all, owedFile);
  if (problems.length) {
    console.error(problems.join("\n"));
    console.error(`\nwords:check failed: ${problems.length} problem${problems.length === 1 ? "" : "s"}. Keep a help line to ${LIMIT} characters, or move the rest to the guide.`);
    process.exit(1);
  }
  console.log(`words:check passed (${all.length} offender${all.length === 1 ? "" : "s"} still owed to V0.11.152 to V0.11.154)`);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main();
