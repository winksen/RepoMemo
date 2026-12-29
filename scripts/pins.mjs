// The pinning rules (V0.4.42), shared by `container:check` and its tests: nothing that runs in CI or in a container may move under
// us. An action is a commit, a base image in a Dockerfile is a digest, and so is every other image the project names.
//
// Each function takes text and returns the problems it finds, as sentences.

const DIGEST = /@sha256:[0-9a-f]{64}$/;
const escapeRegExp = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** `uses:` lines of workflows ([[file, text]]) that name a tag or a branch instead of a commit. */
export function unpinnedActions(workflows) {
  const problems = [];
  for (const [name, text] of workflows) {
    for (const match of text.matchAll(/^\s*-?\s*uses:\s*(\S+)/gm)) {
      const [action, ref] = match[1].split("@");
      if (action.startsWith("./")) continue;
      if (!/^[0-9a-f]{40}$/.test(ref ?? "")) problems.push(`.github/workflows/${name} uses ${match[1]}, which is a tag or branch; pin it to a commit`);
    }
  }
  return problems;
}

/**
 * Checkout steps of workflows ([[file, text]]) that leave the job's token in the checked-out folder (V0.11.242, audit SA-17):
 * `actions/checkout` writes it into `.git/config` unless the step says `persist-credentials: false`, and every later step,
 * a dependency's install script included, can read it there.
 */
export function checkoutsKeepingToken(workflows) {
  const problems = [];
  for (const [name, text] of workflows) {
    const lines = text.split(/\r?\n/);
    for (let index = 0; index < lines.length; index++) {
      const match = lines[index].match(/^(\s*)(- )?uses:\s*actions\/checkout@/);
      if (!match) continue;
      // The step's other keys are the lines indented at least as far as `uses`.
      const key = " ".repeat(match[1].length + (match[2] ? 2 : 0));
      let off = false;
      for (let next = index + 1; next < lines.length && (lines[next].startsWith(key) || lines[next].trim() === ""); next++) {
        if (/^\s*persist-credentials:\s*false\s*(#.*)?$/.test(lines[next])) off = true;
      }
      if (!off) problems.push(`.github/workflows/${name} line ${index + 1} checks out without persist-credentials: false, so the job's token stays in .git/config`);
    }
  }
  return problems;
}

/** `FROM` lines of a Dockerfile that name no digest (a stage defined earlier, and scratch, are fine). */
export function unpinnedFroms(dockerfile, label = "the Dockerfile") {
  const problems = [];
  const earlierStages = new Set();
  for (const match of dockerfile.matchAll(/^FROM\s+(?:--platform=\S+\s+)?(\S+)(?:\s+AS\s+(\S+))?/gim)) {
    const [, image, stage] = match;
    if (image !== "scratch" && !earlierStages.has(image) && !DIGEST.test(image)) problems.push(`${label}'s FROM ${image} names no digest (use image:tag@sha256:...)`);
    if (stage) earlierStages.add(stage);
  }
  return problems;
}

/** The images the project pins somewhere: name before `:tag@sha256:...`, leaving out the project's own and variables. */
export function pinnedImageNames(files) {
  const names = new Set();
  for (const [, text] of files) {
    for (const match of text.matchAll(/(?<![\w./-])([a-z0-9][\w.-]*(?:\/[\w.-]+)*):[\w.-]+@sha256:[0-9a-f]{64}/g)) names.add(match[1]);
  }
  return names;
}

/**
 * Once an image is pinned anywhere, naming it again with a tag and no digest is a problem anywhere: in a workflow, a compose
 * file, a script or a Dockerfile. `files` is [[label, text]].
 */
export function unpinnedImages(files) {
  const problems = [];
  for (const name of pinnedImageNames(files)) {
    const moving = new RegExp(`(?<![\\w./-])${escapeRegExp(name)}:[\\w.-]+(?![\\w.-])(?!@sha256:[0-9a-f]{64})`, "g");
    for (const [label, text] of files) {
      for (const match of text.matchAll(moving)) problems.push(`${label} names ${match[0]}, which moves; pin it by digest like the other uses of ${name}`);
    }
  }
  return problems;
}

/** `toolchain:` lines of workflows ([[file, text]]) that differ from the exact version `rust-toolchain.toml` names (V0.14.231). */
export function driftingToolchains(workflows, toolchainFile) {
  const pinned = toolchainFile.match(/^channel\s*=\s*"([^"]+)"/m)?.[1] ?? "";
  if (!/^\d+\.\d+\.\d+$/.test(pinned)) return [`rust-toolchain.toml names "${pinned}", which moves; name an exact version`];
  return workflows.flatMap(([name, text]) => [...text.matchAll(/^\s+toolchain:\s*(\S+)/gm)]
    .filter((match) => match[1] !== pinned)
    .map((match) => `.github/workflows/${name} installs Rust ${match[1]}; rust-toolchain.toml says ${pinned}`));
}

/** Every pin rule over the project's files: workflows, Dockerfile, compose files, the scripts that run images and the Rust toolchain. */
export function pinProblems({ workflows, dockerfile, others, toolchain }) {
  const files = [...workflows.map(([name, text]) => [`.github/workflows/${name}`, text]), ["Dockerfile", dockerfile], ...others];
  return [...unpinnedActions(workflows), ...checkoutsKeepingToken(workflows), ...unpinnedFroms(dockerfile), ...unpinnedImages(files), ...driftingToolchains(workflows, toolchain)];
}
