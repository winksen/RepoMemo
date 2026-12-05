import { useEffect } from "react";
import { prefetchPath, watchIntent } from "../lib/prefetch";

/** Shows nothing. While the person is signed in, resting on a destination fetches its first read. */
export function PrefetchOnIntent({ accessToken }: { accessToken: string }) {
  useEffect(() => watchIntent((path) => prefetchPath(path, accessToken)), [accessToken]);
  return null;
}
