#!/usr/bin/env node
// Writes docs/WEBHOOK_EVENTS.md, the catalogue of webhook events (V0.12.182), from the table the server sends them by
// (crates/storage/src/outbound_events.rs), so the guide and the payloads cannot disagree.
//
//   node scripts/build-webhook-events.mjs           writes the page
//   node scripts/build-webhook-events.mjs --check   fails when the page is not what the table gives (docs:check, in CI)
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const target = join(root, "docs/WEBHOOK_EVENTS.md");
const lines = (path) => readFileSync(path, "utf8").replace(/\r\n/g, "\n");

const table = /const OUTBOUND_EVENTS[^=]*= &\[\n([^]*?)\n\];/.exec(lines(join(root, "crates/storage/src/outbound_events.rs")))[1];
const TEXT = '"((?:[^"\\\\]|\\\\.)*)"';
const text = (literal) => JSON.parse(`"${literal}"`);
const events = table.split(/\n {4}\},\n?/).filter((entry) => entry.trim()).map((entry) => ({
  name: text(new RegExp(`name: ${TEXT}`).exec(entry)[1]),
  when: text(new RegExp(`when:\\s*${TEXT}`).exec(entry)[1]),
  fields: [...entry.slice(entry.indexOf("fields:")).matchAll(new RegExp(`\\(\\s*${TEXT},\\s*${TEXT},\\s*${TEXT},?\\s*\\)`, "g"))]
    .map((match) => ({ name: text(match[1]), means: text(match[2]), example: JSON.parse(text(match[3])) })),
}));
if (events.length !== (table.match(/OutboundEvent \{/g) ?? []).length || !events.length) throw new Error("the table of events could not be read");

const example = (event) => JSON.stringify({
  id: "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  type: event.name,
  created_at: "2027-01-15T09:30:00.000000+00:00",
  workspace_id: "0f8fad5b-d9cb-469f-a165-70867728950e",
  data: Object.fromEntries(event.fields.map((field) => [field.name, field.example])),
}, null, 2);

const page = `# Webhook events

<!-- Written by scripts/build-webhook-events.mjs from crates/storage/src/outbound_events.rs. Change that table, not this page. -->

What each event of an outbound webhook says. How to add an endpoint is in the [user guide](USER_GUIDE.md#outbound-webhooks).

Every event is a \`POST\` with the same envelope: \`id\` (the same on every attempt, so a receiver can drop a repeat), \`type\`, \`created_at\`, \`workspace_id\` and \`data\`. Events carry identifiers and counts, never titles or text: read the thing itself through the [API](API.md) with a token.

Check the signature before you read the body: \`X-RepoMemo-Signature\` is \`v1=\` and the HMAC-SHA256, in hexadecimal, of \`{X-RepoMemo-Timestamp}.{body}\` with the endpoint's secret. Treat an event or a field you do not know as nothing to do: a release may add some.

| Event | Sent when |
|---|---|
${events.map((event) => `| [\`${event.name}\`](#${event.name.replace(".", "")}) | ${event.when} |`).join("\n")}

${events.map((event) => `## ${event.name}

${event.when}.

${event.fields.length ? `| Field of \`data\` | What it is |\n|---|---|\n${event.fields.map((field) => `| \`${field.name}\` | ${field.means} |`).join("\n")}\n\n` : ""}\`\`\`json
${example(event)}
\`\`\``).join("\n\n")}
`;

if (process.argv.includes("--check")) {
  let now = "";
  try { now = lines(target); } catch { /* not written yet */ }
  if (now !== page) {
    console.error("docs/WEBHOOK_EVENTS.md is not what crates/storage/src/outbound_events.rs gives; run node scripts/build-webhook-events.mjs");
    process.exit(1);
  }
} else {
  writeFileSync(target, page);
}
console.log(`${events.length} webhook events`);
