import { useEffect, useRef } from "react";
import { showToast } from "../components/ui/toast";
import { apiMessage } from "../web/format";
import type { CairnBriefStatus } from "../types";
import { workspaceKeys } from "./queryClient";
import { getSharedCairnBrief, prepareSharedCairnBrief } from "./sharedApi";
import { useServerState } from "./useServerState";

/**
 * A workspace's CAIRN brief (V0.9.159). CAIRN answers in a workspace only once an administrator approved its brief, so the page asks
 * where it is: the first person who opens CAIRN there starts it, and while it is being written the state is asked again every two seconds.
 * `held` is true while CAIRN waits; until the first answer arrives it is false, so the message box does not flash away.
 */
export function useCairnBrief(accessToken: string, workspaceId: string) {
  const [brief, setBrief, query] = useServerState<CairnBriefStatus | null>({
    key: workspaceKeys.cairnBrief(workspaceId),
    fetch: () => getSharedCairnBrief(accessToken, workspaceId),
    initial: null,
    staleTime: 0,
    refetchInterval: (data) => (data?.state === "preparing" ? 2000 : false),
  });
  const started = useRef<string | null>(null);
  async function prepare() {
    try {
      setBrief(await prepareSharedCairnBrief(accessToken, workspaceId));
    } catch (error) {
      showToast("error", apiMessage(error, "CAIRN could not start setting up."));
    }
  }
  // The first opener starts the brief, once for each workspace this page shows.
  useEffect(() => {
    if (brief?.state !== "none" || !brief.required || started.current === workspaceId) return;
    started.current = workspaceId;
    void prepare();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- REACT-3: `prepare` is new at every render; a workspace asks once
  }, [brief?.state, brief?.required, workspaceId]);
  return { brief, held: Boolean(brief?.required), loaded: !query.isLoading, prepare, refresh: () => void query.refetch() };
}
