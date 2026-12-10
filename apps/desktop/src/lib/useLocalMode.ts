import { useEffect, useState } from "react";
import { desktopServer } from "./desktop";
import { platform } from "./platform";

/** Whether this window is the personal edition, talking to the server on this computer. */
export function useLocalMode(): boolean {
  const [local, setLocal] = useState(false);
  useEffect(() => {
    if (!platform.choosesServer) return;
    let cancelled = false;
    Promise.resolve()
      .then(() => desktopServer.mode())
      .then((mode) => { if (!cancelled) setLocal(mode === "local"); }, () => undefined);
    return () => { cancelled = true; };
  }, []);
  return local;
}
