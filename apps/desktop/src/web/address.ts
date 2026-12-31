import { SYSTEM_SECTIONS, WORKSPACE_GROUPS } from "./constants";

/**
 * The address a person sees, and the one the app reads (V0.14.205). The app keeps full ids and its own paths
 * (`/spaces/<id>/map`); the address bar shows `/orgs/<10>/spaces/<10>/knowledge/map`. `publicAddress` writes one,
 * `internalAddress` reads it back, and both leave an address they cannot translate as it is, so old links still open.
 */

/** Base 58: no `0`, `O`, `I` or `l`. */
const ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const LONG = new RegExp(`^[${ALPHABET}]{22}$`);

/** A UUID as 22 characters, reversibly; anything else unchanged. */
export function longId(id: string): string {
  if (!UUID.test(id)) return id;
  let value = BigInt(`0x${id.replace(/-/g, "")}`);
  let out = "";
  for (let index = 0; index < 22; index += 1) {
    out = ALPHABET[Number(value % BigInt(58))] + out;
    value /= BigInt(58);
  }
  return out;
}

/** The UUID `longId` wrote; anything else unchanged. */
export function fullId(short: string): string {
  if (!LONG.test(short)) return short;
  let value = BigInt(0);
  for (const character of short) value = value * BigInt(58) + BigInt(ALPHABET.indexOf(character));
  const hex = value.toString(16).padStart(32, "0");
  if (hex.length !== 32) return short;
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/** Organizations and workspaces are named by the last 10 characters: the list the person has says which is meant. */
const shortId = (id: string) => longId(id).slice(-10);

let organizations: string[] = [];
let workspaces = new Map<string, string>();

/** The organizations and workspaces the signed-in person has, which short ids are matched against. */
export function setKnownPlaces(organizationIds: string[], known: Array<{ id: string; organizationId: string }>) {
  workspaces = new Map(known.map((entry) => [entry.id, entry.organizationId]));
  organizations = [...new Set([...organizationIds, ...workspaces.values()])];
}

/** The one known id that ends as `short` says; `short` itself when none or several do. */
function findId(short: string, ids: Iterable<string>): string {
  if (short.length !== 10) return short;
  const found = [...ids].filter((id) => shortId(id) === short);
  return found.length === 1 ? found[0] : short;
}

/** Items inside a workspace: where the app keeps them, and the menu and submenu the address shows. */
const ITEMS = [
  { internal: "artifacts", menu: "files", submenu: "evidence" },
  { internal: "memory-cards", menu: "knowledge", submenu: "memory" },
  { internal: "projects", menu: "work", submenu: "projects" },
  { internal: "tasks", menu: "work", submenu: "tasks" },
];

const isSystemPage = (name: string) => name !== "overview" && name !== "settings" && (SYSTEM_SECTIONS as readonly string[]).includes(name);
/** The pages listed beside the settings, which their address says; the others are tabs of their own. */
const LISTED_WITH_SETTINGS = ["users", "jobs", "console"];

/** An address as its path parts and its query. */
function split(address: string) {
  const url = new URL(address, "http://app");
  return { parts: url.pathname.split("/").filter(Boolean), query: url.searchParams, search: url.search, hash: url.hash };
}

function join(parts: string[], query: URLSearchParams, hash: string) {
  const search = query.toString();
  return `/${parts.join("/")}${search ? `?${search}` : ""}${hash}`;
}

/** The app's own form of an address, from either form. */
export function internalAddress(address: string): string {
  const { parts, query, search, hash } = split(address);
  const [first, second, third] = parts;
  // The section a settings address names in its path (`ai/policy` is `ai.policy`); one in the query is newer and wins.
  const section = (path: string[]) => { if (path.length && !query.has("section")) query.set("section", path.join(".")); };
  const inWorkspace = (workspace: string, rest: string[]) => {
    const [menu, submenu, item] = rest;
    const known = ITEMS.find((entry) => entry.menu === menu && entry.submenu === submenu);
    let inner = rest;
    if (known && item) inner = [known.internal, known.internal === "tasks" ? item : fullId(item)];
    else if (WORKSPACE_GROUPS.some((group) => group.key === menu && (group.sections as string[]).includes(submenu))) inner = [submenu];
    else if (menu === "settings") { section(rest.slice(1)); inner = [menu]; }
    return ["spaces", findId(workspace, workspaces.keys()), ...inner];
  };
  let out = parts;
  if (first === "orgs" && third === "spaces" && parts[3]) out = inWorkspace(parts[3], parts.slice(4));
  else if (first === "orgs" && second && second !== "new") {
    const organization = findId(second, organizations);
    if (third === "settings" || third === "administration") { section(parts.slice(3)); out = ["orgs", organization, "administration"]; }
    else out = ["orgs", organization, ...parts.slice(2)];
  } else if (first === "spaces" && second) out = inWorkspace(second, parts.slice(2));
  else if (first === "system" && second === "settings" && third) {
    if (isSystemPage(third)) out = ["system", third];
    else { section(parts.slice(2)); out = ["system", "settings"]; }
  } else if (first === "cairn" && second === "admin") { if (third === "settings" && parts[3]) out = ["cairn", "admin", parts[3]]; }
  else if (first === "cairn" && second) out = ["cairn", fullId(second)];
  else if (first === "profile" && second) { section(parts.slice(1)); out = ["profile"]; }
  // Nothing to translate: the address stays exactly as it was written.
  return out === parts && query.toString() === new URLSearchParams(search).toString() ? address : join(out, query, hash);
}

/** The form of an address the address bar shows. */
export function publicAddress(address: string): string {
  const internal = internalAddress(address);
  const { parts, query, hash } = split(internal);
  const [first, second, third, fourth] = parts;
  // Takes the section out of the query, to be written as submenus. No dot may stay in the path: the server reads one as a file.
  const submenu = () => { const key = query.get("section"); query.delete("section"); return key ? key.split(".").map(encodeURIComponent) : []; };
  let out: string[] | null = null;
  if (first === "spaces" && second) {
    const organization = workspaces.get(second);
    if (!organization) return internal;
    const item = ITEMS.find((entry) => entry.internal === third);
    const group = WORKSPACE_GROUPS.find((entry) => (entry.sections as string[]).includes(third));
    let inner = parts.slice(2);
    if (item && fourth) inner = [item.menu, item.submenu, item.internal === "tasks" ? fourth : longId(fourth)];
    else if (group && group.key !== third) inner = [group.key, third];
    else if (third === "settings") inner = [third, ...submenu()];
    out = ["orgs", shortId(organization), "spaces", shortId(second), ...inner];
  } else if (first === "orgs" && second && second !== "new") {
    if (!organizations.includes(second)) return internal;
    out = ["orgs", shortId(second), ...(third === "administration" ? ["settings", ...submenu()] : parts.slice(2))];
  } else if (first === "system" && second) {
    if (second === "settings") out = [first, second, ...submenu()];
    else if (LISTED_WITH_SETTINGS.includes(second)) out = [first, "settings", second];
  } else if (first === "cairn" && second === "admin") { if (third && third !== "activity") out = ["cairn", "admin", "settings", third]; }
  else if (first === "cairn" && second) out = ["cairn", longId(second)];
  else if (first === "profile") out = ["profile", ...submenu()];
  return out ? join(out, query, hash) : internal;
}
