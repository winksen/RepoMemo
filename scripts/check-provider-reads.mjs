#!/usr/bin/env node
// Says which providers' terms were read more than three months ago, or never (V0.13.87). It reads crates/ai/providers.json only, and is
// run by hand before a release, not in CI: a page grows old without any change to the code.
//
//   node scripts/check-provider-reads.mjs   (npm run providers:reads); fails when something is due
import { readFileSync } from "node:fs";

const DAYS = 92;
const providers = JSON.parse(readFileSync(new URL("../crates/ai/providers.json", import.meta.url), "utf8"));
const age = (day) => Math.floor((Date.now() - Date.parse(day)) / 86_400_000);
const clouds = providers.filter((provider) => provider.place === "cloud");
const due = clouds.filter((provider) => provider.terms && age(provider.terms.read) > DAYS);
const never = clouds.filter((provider) => !provider.terms);
for (const provider of due) console.log(`read again: ${provider.name}, ${age(provider.terms.read)} days ago: ${provider.terms.url}`);
if (never.length) console.log(`never read: ${never.map((provider) => provider.name).join(", ")}`);
console.log(`${clouds.length} cloud providers, ${due.length} to read again`);
process.exit(due.length ? 1 : 0);
