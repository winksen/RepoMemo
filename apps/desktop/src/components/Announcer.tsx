import { useAnnouncement } from "../lib/announce";

/** The live region `announce` speaks through. */
export function Announcer() {
  return <div aria-atomic="true" aria-live="polite" className="sr-only" data-testid="announcer" role="status">{useAnnouncement()}</div>;
}
