#!/usr/bin/env node
// How RepoMemo answers when many people use it at once (V0.11.263). Run it against a server started for the purpose, never
// one people work on: it creates a workspace and fills it with about 100,000 passages of made-up text.
//
//   $env:REPOMEMO_LOAD_PASSWORD = "the password"
//   node scripts/load-test.mjs --url http://127.0.0.1:3020 --email you@example.com
//
// Options: --workspace <id> (reuse one already filled), --passages 100000, --people 50,200, --seconds 180.
// The server's limits must be raised for the run; the procedure is in mindmap/technical/performance.md.

import { pathToFileURL } from "node:url";

const SECTIONS_PER_DOCUMENT = 50;
const SECTION_CHARS = 1_500;
const UPLOAD_BYTES = 1024 * 1024;
const THINK_MS = 1_000;
const WORDS = ("deploy release rollback incident database replica backup restore token session cache queue worker retry timeout latency " +
  "index search ranking passage citation review owner approval pipeline build artifact container service gateway proxy certificate " +
  "schema migration column constraint transaction lock quota limit audit alert dashboard metric trace log error warning health").split(" ");

/** The same numbers every run, so two runs read the same text. */
export function random(seed) {
  let state = seed >>> 0 || 1;
  return () => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    state >>>= 0;
    return state / 0x1_0000_0000;
  };
}

function sentence(next, words) {
  return `${Array.from({ length: words }, () => WORDS[Math.floor(next() * WORDS.length)]).join(" ")}.`;
}

/** A Markdown document that indexes into about one passage a section. */
export function document(number) {
  const next = random(number + 1);
  const sections = Array.from({ length: SECTIONS_PER_DOCUMENT }, (_, section) => {
    let body = "";
    while (body.length < SECTION_CHARS) body += `${sentence(next, 8 + Math.floor(next() * 10))} `;
    return `## Note ${number}.${section + 1}: ${sentence(next, 4)}\n\n${body.trim()}\n`;
  });
  return `# Load test document ${number}\n\n${sections.join("\n")}`;
}

/** The value `share` of the way through the sorted times: 0.5 is the median. */
export function percentile(times, share) {
  if (times.length === 0) return null;
  const sorted = [...times].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(share * sorted.length) - 1))];
}

/** What a virtual person does, and how often out of a hundred. */
export const SCENARIOS = [
  { name: "Search", weight: 40 },
  { name: "Ask (retrieval only)", weight: 20 },
  { name: "Dashboard", weight: 15 },
  { name: "Workspace overview", weight: 15 },
  { name: "Upload 1 MB", weight: 10 },
];

export function pick(share) {
  let left = share * SCENARIOS.reduce((sum, scenario) => sum + scenario.weight, 0);
  for (const scenario of SCENARIOS) {
    left -= scenario.weight;
    if (left < 0) return scenario.name;
  }
  return SCENARIOS.at(-1).name;
}

const wait = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));

function client(url) {
  let tokens = null;
  let refreshing = null;
  const send = async (path, init = {}) => {
    const headers = { ...(tokens ? { Authorization: `Bearer ${tokens.access_token}` } : {}), ...init.headers };
    return fetch(`${url}${path}`, { ...init, headers });
  };
  const refresh = () => (refreshing ??= (async () => {
    const response = await fetch(`${url}/v1/auth/refresh`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ refresh_token: tokens.refresh_token }) });
    if (!response.ok) throw new Error(`the session could not be renewed (${response.status})`);
    tokens = await response.json();
  })().finally(() => { refreshing = null; }));
  const call = async (path, init) => {
    let response = await send(path, init);
    if (response.status === 401 && tokens) {
      await refresh();
      response = await send(path, init);
    }
    return response;
  };
  const json = async (path, body) => {
    const response = await call(path, body === undefined ? {} : { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
    if (!response.ok) throw new Error(`${path} answered ${response.status}: ${await response.text()}`);
    return response.json();
  };
  return {
    call,
    json,
    async signIn(email, password) {
      tokens = await json("/v1/auth/login", { email, password });
    },
  };
}

async function newWorkspace(api) {
  const [organization] = await api.json("/v1/organizations");
  if (!organization) throw new Error("this account belongs to no organization");
  const created = await api.json("/v1/workspaces", { organization_id: organization.id, name: `Load test ${new Date().toISOString().slice(0, 16)}` });
  return created.workspace.id;
}

async function fill(api, workspace, target) {
  const passages = async () => (await api.json(`/v1/workspaces/${workspace}/overview`)).chunk_count;
  const documents = Math.ceil(target / SECTIONS_PER_DOCUMENT);
  let have = await passages();
  if (have >= target * 0.95) return have;
  let next = 0;
  const writer = async () => {
    while (next < documents) {
      const number = next++;
      await api.json(`/v1/workspaces/${workspace}/artifacts/text`, { title: `load-${number}.md`, content: document(number), language: "markdown" });
      if (number % 100 === 0) console.log(`  sent ${number} of ${documents} documents`);
    }
  };
  await Promise.all(Array.from({ length: 4 }, writer));
  // Indexing runs behind; wait until it has caught up, or has stopped moving.
  let still = 0;
  while (have < target * 0.95 && still < 60) {
    await wait(5_000);
    const now = await passages();
    still = now === have ? still + 1 : 0;
    have = now;
    console.log(`  ${have.toLocaleString()} passages indexed`);
  }
  return have;
}

async function act(api, workspace, name, next, upload) {
  const query = `${WORDS[Math.floor(next() * WORDS.length)]} ${WORDS[Math.floor(next() * WORDS.length)]}`;
  const search = (text, limit) => api.call(`/v1/workspaces/${workspace}/search`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ query: text, limit }) });
  if (name === "Search") return search(query, 20);
  // What Ask does before it calls a model: a whole question, and the passages that would be given to it.
  if (name === "Ask (retrieval only)") return search(`how do we handle the ${query} when it fails?`, 8);
  if (name === "Dashboard") return api.call("/v1/dashboard");
  if (name === "Workspace overview") return api.call(`/v1/workspaces/${workspace}/overview`);
  return api.call(`/v1/workspaces/${workspace}/artifacts/upload`, { method: "POST", headers: { "Content-Type": "text/plain", "X-RepoMemo-Filename": `upload-${Date.now()}-${Math.floor(next() * 1e6)}.txt` }, body: upload });
}

async function run(api, workspace, people, seconds) {
  const upload = Buffer.alloc(UPLOAD_BYTES, "an uploaded line of text for the load test\n");
  const results = new Map(SCENARIOS.map((scenario) => [scenario.name, { times: [], errors: 0 }]));
  const until = Date.now() + seconds * 1000;
  const person = async (number) => {
    const next = random(1_000 + number);
    await wait(next() * THINK_MS);
    while (Date.now() < until) {
      const name = pick(next());
      const result = results.get(name);
      const started = performance.now();
      try {
        const response = await act(api, workspace, name, next, upload);
        await response.arrayBuffer();
        if (response.ok) result.times.push(performance.now() - started);
        else result.errors += 1;
      } catch {
        result.errors += 1;
      }
      await wait(THINK_MS * (0.5 + next()));
    }
  };
  await Promise.all(Array.from({ length: people }, (_, number) => person(number)));
  return results;
}

export function report(people, results) {
  const ms = (value) => (value === null ? "—" : `${Math.round(value)} ms`);
  const rows = [...results].map(([name, { times, errors }]) => `| ${name} | ${people} | ${times.length} | ${ms(percentile(times, 0.5))} | ${ms(percentile(times, 0.95))} | ${errors} |`);
  return rows.join("\n");
}

function arg(name, fallback) {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 && process.argv[at + 1] ? process.argv[at + 1] : fallback;
}

async function main() {
  const url = arg("url", "http://127.0.0.1:3020").replace(/\/$/, "");
  const email = arg("email");
  const password = process.env.REPOMEMO_LOAD_PASSWORD;
  if (!email || !password) throw new Error("give --email, and the password in REPOMEMO_LOAD_PASSWORD");
  const api = client(url);
  await api.signIn(email, password);
  const workspace = arg("workspace") ?? (await newWorkspace(api));
  console.log(`workspace ${workspace}`);
  const passages = await fill(api, workspace, Number(arg("passages", "100000")));
  console.log(`${passages.toLocaleString()} passages\n`);
  const tables = [];
  for (const people of arg("people", "50,200").split(",").map(Number)) {
    console.log(`${people} people …`);
    tables.push(report(people, await run(api, workspace, people, Number(arg("seconds", "180")))));
  }
  console.log(`\n${passages.toLocaleString()} passages\n\n| What | People | Answered | p50 | p95 | Errors |\n|---|---|---|---|---|---|\n${tables.join("\n")}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((error) => {
    console.error(`load-test: ${error.message}`);
    process.exit(1);
  });
}
