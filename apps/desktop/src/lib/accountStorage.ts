/**
 * What the browser keeps for one account (V0.11.36): the console's command history, CAIRN's last chat and the workspace CAIRN was last
 * used in. Each key names the account, and signing out removes that account's entries, so the next person on the browser sees none of
 * them. Entries from before, which named no account, are removed at the first sign-in.
 */
const PREFIX = "repomemo.account.";

/** Keys written before V0.11.36, which belonged to whoever used the browser. */
const UNKEYED = ["repomemo.system.console-history", "repomemo.cairn.workspace"];
const UNKEYED_PREFIXES = ["repomemo.assistant.last-chat."];

let account: string | null = null;

/** Called when a person is signed in: their keys are theirs from now on, and the old unkeyed entries go. */
export function keepForAccount(userId: string) {
  account = userId;
  sweepUnkeyed();
}

/** The key under which `name` is kept for the signed-in person, or `null` when nobody is signed in (nothing is then kept). */
export function accountKey(name: string): string | null {
  return account ? `${PREFIX}${account}.${name}` : null;
}

function removeWhere(matches: (key: string) => boolean) {
  try {
    for (const key of Object.keys(window.localStorage)) if (matches(key)) window.localStorage.removeItem(key);
  } catch {
    // storage unavailable: nothing was kept
  }
}

function sweepUnkeyed() {
  removeWhere((key) => UNKEYED.includes(key) || UNKEYED_PREFIXES.some((prefix) => key.startsWith(prefix)));
}

/** At sign-out: everything kept for the account goes. */
export function forgetAccount() {
  const prefix = account ? `${PREFIX}${account}.` : PREFIX;
  removeWhere((key) => key.startsWith(prefix));
  account = null;
}

export function readAccount(name: string): string | null {
  const key = accountKey(name);
  try { return key ? window.localStorage.getItem(key) : null; } catch { return null; }
}

export function writeAccount(name: string, value: string | null) {
  const key = accountKey(name);
  if (!key) return;
  try {
    if (value === null) window.localStorage.removeItem(key);
    else window.localStorage.setItem(key, value);
  } catch {
    // only a convenience
  }
}
