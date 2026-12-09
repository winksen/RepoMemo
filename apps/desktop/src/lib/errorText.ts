/** What a failed request says, in one plain sentence (V0.11.155). */

/** The server's `code` mapped to a sentence where the server's own message would not help a person. */
const SENTENCES: Record<string, string> = {
  unauthorized: "Your session has ended. Sign in again.",
  rate_limited: "Too many requests. Wait a moment and try again.",
  internal_error: "The server could not complete this request.",
  mfa_required: "Enter your two-step code to continue.",
};

/** The request reference the server sent with a failure on its side (a 5xx), for the toast to offer to copy (V0.11.6). */
export function withRequestReference(message: string, error: { status?: number; requestId?: string }): string {
  if (!error.requestId || error.status === undefined || error.status < 500) return message;
  return `${message.replace(/\s+$/, "")} Reference ${error.requestId}.`;
}

/**
 * The sentence for an error: the table's sentence for a known `code`, the server's own message for any other, and `fallback` when
 * the error carries no message (the server could not be reached). The request reference stays on a failure of the server's.
 */
export function errorText(error: unknown, fallback: string): string {
  if (!error || typeof error !== "object" || !("message" in error)) return fallback;
  const carried = error as { code?: string; message?: unknown; requestId?: string; status?: number };
  const message = (carried.code ? SENTENCES[carried.code] : undefined) ?? String(carried.message ?? "");
  return message ? withRequestReference(message, carried) : fallback;
}
