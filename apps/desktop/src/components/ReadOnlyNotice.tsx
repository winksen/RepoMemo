import { getSharedHealth, type ReadOnlyMode } from "../lib/sharedApi";
import { healthKey } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import { formatTime } from "../web/format";

/** The mode in force, asked again every minute; `null` while changes can be made. */
export function useReadOnlyMode() {
  return useServerState<ReadOnlyMode | null>({
    key: healthKey, fetch: async () => (await getSharedHealth()).read_only ?? null, initial: null, refetchInterval: 60_000,
  });
}

/** Says on every page that nothing can be changed, why, and until when (V0.12.154). It is a lasting state, so it is not a toast. */
export function ReadOnlyNotice() {
  const [mode] = useReadOnlyMode();
  if (!mode) return null;
  return <div className="shared-cairn-setup" role="status">
    <strong>Read-only for now</strong>
    <p>{mode.reason} You can read and search; changes are refused{mode.until ? <> until about {formatTime(mode.until)}</> : null}.</p>
  </div>;
}
