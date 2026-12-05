import { useEffect } from "react";
import { refreshFor, setAccountStreamOpen } from "../lib/accountStream";
import { useLiveEventHub, useLiveEvents } from "../lib/liveEvents";

/** Shows nothing. Holds the account's event stream while the person is signed in and refreshes what it says has changed. */
export function AccountEvents({ accessToken, userId }: { accessToken: string; userId: string }) {
  const hub = useLiveEventHub("/v1/profile/events", accessToken);
  const connected = useLiveEvents((event) => refreshFor(event, userId), hub);
  useEffect(() => {
    setAccountStreamOpen(connected);
    // What happened before the stream opened was not sent on it.
    if (connected) refreshFor({ type: "resync" }, userId);
    return () => setAccountStreamOpen(false);
  }, [connected, userId]);
  return null;
}
