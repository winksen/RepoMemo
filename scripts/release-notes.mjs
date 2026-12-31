#!/usr/bin/env node
// The text of a release page (V0.4.39), written from the changelog so that nobody edits it by hand.
//
//   node scripts/release-notes.mjs [--version 0.4.39] [--owner repomemo] [--repo winksen/RepoMemo]
//
// It prints the changelog entry of the version (without its heading), then what the release holds: the four images on
// GHCR, the three server archives with their checksum file and the installers inside them. The version defaults to the
// one in package.json. It reads files only.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

export const IMAGES = ["server", "converter", "edge", "web"];
export const ARCHIVES = [
  ["Linux x64", "linux", "x64", "tar.gz"],
  ["Linux arm64", "linux", "arm64", "tar.gz"],
  ["Windows x64", "windows", "x64", "zip"],
];

/** The changelog's entry for a version: the lines under `## V<version> (date)` up to the next `## `. */
export function changelogEntry(changelog, version) {
  const lines = changelog.replace(/\r\n/g, "\n").split("\n");
  const start = lines.findIndex((line) => new RegExp(`^## V${version.replace(/\./g, "\\.")} \\(`).test(line));
  if (start < 0) throw new Error(`CHANGELOG.md has no entry for V${version}`);
  let end = lines.findIndex((line, index) => index > start && line.startsWith("## "));
  if (end < 0) end = lines.length;
  const entry = lines.slice(start + 1, end).join("\n").trim();
  if (!entry) throw new Error(`the changelog entry of V${version} is empty`);
  return entry;
}

// Which system and whom each file is for, by its name. The first pattern that fits decides.
const KINDS = [
  [/^RepoMemo-Personal_.*-setup\.exe$/, "Windows x64", "One person, on their own computer"],
  [/portable.*\.zip$/i, "Windows x64", "One person, without installing"],
  [/^RepoMemo-Personal_.*\.(AppImage|deb|rpm)$/, "Linux x64", "One person, on their own computer"],
  [/_x64-offline\.exe$/, "Windows x64", "A team's server, on a computer without a network"],
  [/_x64-setup\.exe$|\.msi$/, "Windows x64", "A team's server"],
  [/\.dmg$/, "macOS", "A team's server"],
  [/^RepoMemo[_-].*\.(AppImage|deb|rpm)$/, "Linux x64", "A team's server"],
  [/^repomemo-server-.*-linux-arm64\./, "Linux arm64", "Whoever runs the server"],
  [/^repomemo-server-.*-linux-x64\./, "Linux x64", "Whoever runs the server"],
  [/^repomemo-server-.*-windows-x64\./, "Windows x64", "Whoever runs the server"],
  [/^repomemo-console-.*-linux-arm64$/, "Linux arm64", "An administrator, without the server"],
  [/^repomemo-console-.*-linux-x64$/, "Linux x64", "An administrator, without the server"],
  [/^repomemo-console-.*-windows-x64\.exe$/, "Windows x64", "An administrator, without the server"],
  [/^repomemo-compose-.*\.tar\.gz$|^quickstart\.sh$/, "Any with Docker", "Whoever runs the server"],
];

/** A table of the files a release holds, from `{ name, bytes }`. Signatures, sums, feeds and bills of materials are left out. */
export function fileTable(files) {
  const rows = files
    .flatMap(({ name, bytes }) => {
      const kind = KINDS.find(([pattern]) => pattern.test(name));
      return kind ? [`| \`${name}\` | ${kind[1]} | ${(bytes / 1048576).toFixed(1)} MB | ${kind[2]} |`] : [];
    })
    .sort();
  return rows.length === 0 ? "" : ["### Files", "", "| File | System | Size | For |", "|---|---|---|---|", ...rows].join("\n");
}

/** The whole page: the entry, then what the release holds. */
export function releaseNotes({ changelog, version, owner, repo, files = [] }) {
  const registry = `ghcr.io/${owner.toLowerCase()}`;
  const lines = [changelogEntry(changelog, version), "", "---", "", "## What this release holds", ""];
  lines.push("### Container images", "");
  lines.push(`Four images for \`linux/amd64\` and \`linux/arm64\`, named \`${version}\`, \`${version.replace(/\.\d+$/, "")}\` and \`latest\`:`, "");
  for (const name of IMAGES) lines.push(`- \`${registry}/repomemo-${name}:${version}\``);
  lines.push("", `Run them with \`REPOMEMO_VERSION=${version}\` in \`.env\`, then \`docker compose pull && docker compose up -d\`.`);
  lines.push(`Each carries a signed build attestation and an SBOM: see [verifying an image](https://github.com/${repo}/blob/v${version}/docs/VERIFYING_IMAGES.md).`, "");
  lines.push("### Quick start (containers)", "");
  lines.push("```bash", `curl -fsSL https://github.com/${repo}/releases/download/v${version}/quickstart.sh | sh -s -- --version ${version} --dir repomemo`, "```", "");
  lines.push(`It fetches \`repomemo-compose-${version}.tar.gz\` (the compose file, \`.env.example\`, the init, upgrade and backup scripts), checks it against \`SHA256SUMS\` and unpacks it; then \`sh deploy/init.sh --host <name>\` and \`docker compose pull && docker compose up -d --wait\`. See [the quick start](https://github.com/${repo}/blob/v${version}/docs/QUICK_START.md).`, "");
  lines.push("### Server archives", "");
  for (const [label, os, arch, extension] of ARCHIVES) lines.push(`- ${label}: \`repomemo-server-${version}-${os}-${arch}.${extension}\``);
  lines.push("- `SHA256SUMS`: check a download with `sha256sum --check --ignore-missing SHA256SUMS`", "");
  lines.push("### Apps", "");
  lines.push(`- Windows, on your own computer: \`RepoMemo-Personal_${version}_x64-setup.exe\`, or the portable zip`);
  lines.push(`- Linux, on your own computer: \`RepoMemo-Personal_${version}_amd64.AppImage\`, \`.deb\` (Debian, Ubuntu) or \`_x86_64.rpm\` (Fedora)`);
  lines.push(`- Windows, for a team's server: \`RepoMemo_${version}_x64-setup.exe\` (\`_x64-offline.exe\` carries WebView2)`);
  lines.push("- Linux, for a team's server: an AppImage, a .deb and an .rpm; macOS: a universal .dmg");
  lines.push(`- The Windows files are not signed yet: [verify and run an unsigned download](https://github.com/${repo}/blob/v${version}/docs/PERSONAL.md#verify-and-run-an-unsigned-download)`, "");
  lines.push("### Installers", "");
  lines.push(`- Debian and Ubuntu: \`sudo apt install ./repomemo-server-${version}-linux-x64.deb\`; Fedora: \`sudo dnf install ./repomemo-server-${version}-linux-x64.rpm\` (or \`arm64\`)`);
  lines.push(`- Windows: run \`repomemo-server-${version}-windows-x64.msi\``);
  lines.push("- Linux: `sudo sh service/install.sh --generate-secrets --start` from the unpacked archive (a systemd service)");
  lines.push("- Windows: `.\\service\\install.ps1 -GenerateSecrets -Start` from the unpacked archive, in an administrator PowerShell (a Windows service)");
  lines.push(`- Upgrading and rolling back: [docs/DIRECT_UPGRADE.md](https://github.com/${repo}/blob/v${version}/docs/DIRECT_UPGRADE.md)`, "");
  const table = fileTable(files);
  if (table) lines.push(table, "");
  return `${lines.join("\n").trimEnd()}\n`;
}

function option(name, fallback) {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 && process.argv[at + 1] ? process.argv[at + 1] : fallback;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const version = option("version", JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version);
    const repo = option("repo", "winksen/RepoMemo");
    const owner = option("owner", repo.split("/")[0]);
    const folder = option("files", "");
    const files = folder ? readdirSync(folder).map((name) => ({ name, bytes: statSync(join(folder, name)).size })) : [];
    process.stdout.write(releaseNotes({ changelog: readFileSync(join(root, "CHANGELOG.md"), "utf8"), version, owner, repo, files }));
  } catch (error) {
    console.error(`release-notes: ${error.message}`);
    process.exit(1);
  }
}
