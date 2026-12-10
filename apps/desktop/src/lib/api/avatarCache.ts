// Profile pictures fetched in this page, as object URLs by user. In a module of its own so that ending the session can
// empty it without the request layer depending on the rest of the API.
export const avatarCache = new Map<string, Promise<string | null>>();

/** Lets go of every picture: nothing of an account stays in the page after its session. */
export function forgetAvatars() {
  for (const pending of avatarCache.values()) {
    void pending.then((url) => { if (url) URL.revokeObjectURL(url); });
  }
  avatarCache.clear();
}
