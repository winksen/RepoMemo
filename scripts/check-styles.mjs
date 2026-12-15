#!/usr/bin/env node
// Keeps the web app's stylesheets manageable (roadmap C11) and stops them drifting (track K):
//
//   - no stylesheet over 1,000 lines, and `src/styles/index.ts` imports every file of
//     `src/styles/` once, in the order of their numbers (the order is the cascade);
//   - no bare `input`, `select`, `textarea` or `button` selector (alone, or at the end of a path
//     such as `.page-form input`) outside the base reset (the top of 01-tokens-and-shared-web.css,
//     before its "Shared web mode" comment): a control is styled through its class (`.rm-input`, `.rm-button`…), never from a page;
//   - no hex, rgb or hsl colour outside a `:root` or `[data-theme]` token block;
//   - no `z-index` that is not a `var(--layer-*)` token (0, -1 and auto are allowed);
//   - no `height` or `min-height` in pixels on a button, input, select or dropdown trigger:
//     controls take `var(--control-height)` and its siblings;
//   - no frame inside a frame (V0.11.158): a `*-card` container inside another `*-card` container that sets its own border,
//     background or shadow (a card holds rows, not cards); `box-shadow` itself is for menus, dialogs, toasts and the floating CAIRN button;
//   - nothing that pushes a page sideways (V0.11.339): no `width` or `min-width` over 480 px (a page takes a width
//     token, `--page-reading` or `--page-form`, as its `max-width`), and no `white-space: nowrap` without either
//     `text-overflow: ellipsis` or an `overflow` that scrolls;
//   - no raw spacing (V0.11.403): a gap, margin or padding takes a `--space-*` token, never a pixel value of its own.
//
// What the tree already did before these rules is listed in `scripts/styles-baseline.json`. The
// check fails for anything not in that list (a new violation) and for a listed entry that is gone
// (remove it, so the list only shrinks).
//
//   node scripts/check-styles.mjs                          (npm run styles:check)
//   node scripts/check-styles.mjs --update-baseline        rewrite the list after a cleanup
//   node scripts/check-styles.mjs --dir <folder> --baseline <file>    check another folder (the tests do)
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const option = (name) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const src = join(root, "apps", "desktop", "src");
const stylesDir = option("--dir") ?? join(src, "styles");
const baselinePath = option("--baseline") ?? join(root, "scripts", "styles-baseline.json");
const updateBaseline = args.includes("--update-baseline");
const LIMIT = 1000;
const problems = [];

function* stylesheets(directory) {
  for (const entry of readdirSync(directory)) {
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) yield* stylesheets(path);
    else if (entry.endsWith(".css")) yield path;
  }
}

for (const path of stylesheets(option("--dir") ?? src)) {
  const lines = readFileSync(path, "utf8").split("\n").length;
  if (lines > LIMIT) problems.push(`${relative(root, path)} has ${lines} lines (limit ${LIMIT}); split it where a section starts`);
}

/** The `shared-*` classes the source names: whole, or as a prefix an expression completes (`shared-rail-${tab}`). */
function* sources(directory) {
  for (const entry of readdirSync(directory)) {
    if (entry === "styles" || entry === "test") continue;
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) yield* sources(path);
    else if (/\.(ts|tsx|html)$/.test(entry)) yield path;
  }
}

export function unnamedClasses(css, source) {
  const named = new Set(source.match(/shared-[\w-]+/g) ?? []);
  const prefixes = [...source.matchAll(/(shared-[\w-]*-)\$\{/g)].map((match) => match[1]);
  const selectors = css.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\{[^{}]*\}/g, "{}");
  const classes = new Set([...selectors.matchAll(/\.(shared-[\w-]+)/g)].map((match) => match[1]));
  return [...classes].filter((name) => !named.has(name) && !prefixes.some((prefix) => name.startsWith(prefix))).sort();
}

const files = readdirSync(stylesDir).filter((name) => /^\d\d-.*\.css$/.test(name)).sort();
const index = readFileSync(join(stylesDir, "index.ts"), "utf8");
const imported = [...index.matchAll(/^import "\.\/([^"]+\.css)";$/gm)].map((match) => match[1]);
if (JSON.stringify(imported) !== JSON.stringify(files)) {
  problems.push(`styles/index.ts must import ${files.join(", ")} in that order; it imports ${imported.join(", ") || "nothing"}`);
}

/** The rules of a stylesheet as `{ head, body, line, parents }`; at-rules are looked through. */
function rules(text) {
  const clean = text.replace(/\/\*[\s\S]*?\*\//g, (comment) => comment.replace(/[^\n]/g, " "));
  const found = [];
  const stack = [];
  let buffer = "";
  let line = 1;
  let startLine = 1;
  for (const character of clean) {
    if (character === "\n") line += 1;
    if (character === "{") {
      stack.push({ head: buffer.trim(), line: startLine, body: "" });
      buffer = "";
      continue;
    }
    if (character === "}") {
      const top = stack.pop();
      if (top) {
        top.body += buffer;
        found.push({ ...top, parents: stack.map((entry) => entry.head) });
      }
      buffer = "";
      startLine = line;
      continue;
    }
    if (buffer.trim() === "") startLine = line;
    buffer += character;
    if (character === ";" && stack.length) {
      stack[stack.length - 1].body += buffer;
      buffer = "";
    }
  }
  return found;
}

const BARE = /^(input|select|textarea|button)(:[\w-]+(\([^)]*\))?|\[[^\]]*\])*$/;
const CONTROL_CLASS = /(^|[-_.])(button|btn|input|select|trigger)$/;
const TOKEN_BLOCK = /^(html)?:root\b|^(html)?\[data-theme/;
const CARD = /\.[\w-]*-card(?![\w-])/;
const FRAME = /(?:^|[;\s])(border(?:-(?:top|right|bottom|left))?|background(?:-color)?|box-shadow)\s*:\s*(?!none\b|transparent\b|0\b|inherit\b)[^;]+/;
const COLOUR = /#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?)\([^)]*\)/g;

/** Every way a stylesheet breaks the rules above, as lines that name the file and the selector. */
function violationsIn(file, text) {
  const found = [];
  const resetEnd = file.startsWith("01-") ? text.search(/Shared web mode/) : -1;
  const resetLines = resetEnd < 0 ? 0 : text.slice(0, resetEnd).split("\n").length;
  for (const rule of rules(text)) {
    if (rule.head.startsWith("@") || rule.parents.some((parent) => /^@(keyframes|font-face)/.test(parent))) continue;
    const selectors = rule.head.split(",").map((selector) => selector.replace(/\s+/g, " ").trim()).filter(Boolean);
    const inReset = rule.line < resetLines;
    const add = (kind, selector, detail) => found.push(`${kind} | ${file} | ${selector} | ${detail}`);

    for (const selector of selectors) {
      const last = selector.split(/[\s>+~]+/).filter(Boolean).pop() ?? "";
      const pure = !/[\s>+~]/.test(selector);
      if (BARE.test(last) && !(inReset && pure)) add("bare element", selector, "style it through its class");
      const parts = selector.split(/\s*[\s>+~]\s*/).filter(Boolean);
      if (!inReset && parts.length > 1 && CARD.test(parts.at(-1) ?? "") && parts.slice(0, -1).some((part) => CARD.test(part)) && FRAME.test(rule.body)) add("nested card", selector, "a card inside a card draws no frame of its own");
      if (inReset) continue;
      const isControl = BARE.test(last) ? !last.startsWith("textarea") : (last.match(/\.[\w-]+/g) ?? []).some((name) => CONTROL_CLASS.test(name));
      if (!isControl) continue;
      for (const match of rule.body.matchAll(/(?:^|[;\s])((?:min-)?height)\s*:\s*(\d+px)\s*(?=;|$)/g)) add("control height", selector, `${match[1]}: ${match[2]}`);
    }
    if (!selectors.every((selector) => TOKEN_BLOCK.test(selector))) {
      for (const match of rule.body.matchAll(COLOUR)) add("raw colour", selectors.join(", "), match[0]);
    }
    for (const match of rule.body.matchAll(/z-index\s*:\s*([^;]+)/g)) {
      const value = match[1].trim();
      if (!/^var\(--layer-[\w-]+\)$/.test(value) && !/^(0|-1|auto)$/.test(value)) add("raw layer", selectors.join(", "), `z-index: ${value}`);
    }
    for (const match of rule.body.matchAll(/(?:^|[;\s])((?:min-)?width)\s*:\s*(\d+)px\s*(?=;|$)/g)) {
      if (Number(match[2]) > 480) add("fixed width", selectors.join(", "), `${match[1]}: ${match[2]}px`);
    }
    for (const match of rule.body.matchAll(/(?:^|[;\s])((?:row-|column-)?gap|margin(?:-[a-z]+)?|padding(?:-[a-z]+)?)\s*:\s*([^;]+)/g)) {
      if (/(^|[\s(,])-?\d*[1-9]\d*(\.\d+)?px\b/.test(match[2])) add("raw spacing", selectors.join(", "), `${match[1]}: ${match[2].trim()}`);
    }
    if (/white-space\s*:\s*nowrap/.test(rule.body) && !/text-overflow\s*:\s*ellipsis/.test(rule.body) && !/overflow(?:-x)?\s*:\s*(?:auto|scroll)/.test(rule.body)) add("nowrap", selectors.join(", "), "cut it with an ellipsis or let it scroll");
  }
  return found;
}

// The rules must keep catching what they exist for: a planted stylesheet has to trip each of them,
// and its clean twin none.
const PLANTED = [".page-form input { height: 40px; }", ".card { color: #ff0000; z-index: 5; }", ".rm-button.mine { min-height: 30px; }", ".shared-a-card .shared-b-card { border: 1px solid; }", ".wide { width: 600px; }", ".cut { white-space: nowrap; }", ".loose { padding: 13px; }"].join(" ");
const CLEAN = ":root { --ok: #123456; } .shared-a-card .shared-b-card { margin: 0; } .shared-a-card .shared-c-title { border: 1px solid; } .fine { color: var(--color-text); z-index: var(--layer-raised); min-height: var(--control-height); } .narrow { width: 480px; max-width: 1200px; } .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .strip { overflow-x: auto; white-space: nowrap; } .tight { gap: var(--space-8); margin: 0 auto; padding: 0; }";
const caught = new Set(violationsIn("01-planted.css", PLANTED).map((violation) => violation.split(" | ")[0]));
for (const kind of ["bare element", "raw colour", "raw layer", "control height", "nested card", "fixed width", "nowrap", "raw spacing"]) {
  if (!caught.has(kind)) problems.push(`the style check no longer catches a planted ${kind}`);
}
if (violationsIn("02-clean.css", CLEAN).length) problems.push("the style check refuses a clean stylesheet");

// A `shared-*` class no source file names is a rule nothing uses (V0.11.64). Only the app's own styles are judged this way.
if (!option("--dir")) {
  const source = [...sources(src)].map((path) => readFileSync(path, "utf8")).join("\n");
  const css = files.map((file) => readFileSync(join(stylesDir, file), "utf8")).join("\n");
  for (const name of unnamedClasses(css, source)) problems.push(`the class .${name} is styled but no source file names it; remove its rules`);
}

const violations = files.flatMap((file) => violationsIn(file, readFileSync(join(stylesDir, file), "utf8"))).sort();

if (updateBaseline) {
  writeFileSync(baselinePath, `${JSON.stringify(violations, null, 2)}\n`);
  console.log(`Wrote ${violations.length} entries to ${relative(root, baselinePath)}.`);
  process.exit(0);
}

const baseline = existsSync(baselinePath) ? JSON.parse(readFileSync(baselinePath, "utf8")) : [];
const allowed = new Map();
for (const entry of baseline) allowed.set(entry, (allowed.get(entry) ?? 0) + 1);
for (const violation of violations) {
  const left = allowed.get(violation) ?? 0;
  if (left > 0) allowed.set(violation, left - 1);
  else {
    const [kind, file, selector, detail] = violation.split(" | ");
    problems.push(`${file}: ${kind} in \`${selector}\` (${detail})`);
  }
}
for (const [entry, left] of allowed) {
  if (left > 0) problems.push(`gone from the styles, remove it from scripts/styles-baseline.json (npm run styles:check -- --update-baseline): ${entry}`);
}

if (problems.length) {
  for (const problem of problems) console.error(`✗ ${problem}`);
  process.exit(1);
}
console.log(`Stylesheets are under ${LIMIT} lines and imported in order (${files.length} files in src/styles); no new bare element style, raw colour, raw layer, raw control height, fixed width, bare nowrap or raw spacing (${baseline.length} older ones are listed in scripts/styles-baseline.json).`);
