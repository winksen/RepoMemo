import assert from "node:assert/strict";
import { test } from "node:test";

import { wrongAddresses } from "./check-addresses.mjs";

const expected = { repository: "acme/RepoMemo", registry: "ghcr.io/acme" };

test("an address of another owner is named with its line", () => {
  const text = "ok https://github.com/acme/RepoMemo/releases\nno https://api.github.com/repos/other/repomemo/releases\nimage ghcr.io/other/repomemo-web:1\n";
  assert.deepEqual(wrongAddresses(text, expected), ["2: github.com/repos/other/repomemo", "3: ghcr.io/other/repomemo"]);
  assert.deepEqual(wrongAddresses("${X:-ghcr.io/other}/y", expected), ["1: :-ghcr.io/other"]);
});

test("the publisher's addresses and other projects pass", () => {
  const text = "https://github.com/acme/RepoMemo.git ghcr.io/acme/repomemo-server ${X:-ghcr.io/acme} ghcr.io/aquasecurity/trivy github.com/tauri-apps/tauri";
  assert.deepEqual(wrongAddresses(text, expected), []);
});
