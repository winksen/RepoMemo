import { PushPinIcon as PushPin, TrashIcon as Trash } from "@phosphor-icons/react";
import { workspaceKeys } from "../lib/queryClient";
import { deleteSharedSearchPin, listSharedSearchPins } from "../lib/sharedApi";
import { useErrorToast } from "../lib/useErrorToast";
import { useServerState } from "../lib/useServerState";
import type { SearchPin } from "../types";
import { apiMessage } from "../web/format";
import { ICON_SIZE } from "./ui/icon";
import { IconButton } from "./ui/icon-button";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

/** The pinned results of a workspace (V0.14.99), with how often each was opened. They are pinned from a result. */
export function SearchPinsPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [pins, setPins, state] = useServerState<SearchPin[]>({ key: workspaceKeys.searchPins(workspaceId), fetch: () => listSharedSearchPins(accessToken, workspaceId), initial: [] });
  useErrorToast(state.error, "The pinned results could not be read.");

  async function remove(pin: SearchPin) {
    try {
      await deleteSharedSearchPin(accessToken, workspaceId, pin.id);
      setPins(pins.filter((other) => other.id !== pin.id));
    } catch (error) {
      showToast("error", apiMessage(error, "The result could not be unpinned."));
    }
  }

  if (!pins.length) return null;
  return (
    <section aria-labelledby="search-pins-title" className="shared-settings-group">
      <PanelHeading icon={PushPin} id="search-pins-title" title="Pinned results" />
      <ul aria-label="Pinned results" className="shared-version-list">
        {pins.map((pin) => <li key={pin.id}>
          <div><strong>{pin.query}</strong><small>{pin.title} · {pin.opened === 1 ? "opened once" : `opened ${pin.opened} times`}</small></div>
          <div className="shared-version-actions"><IconButton label={`Unpin “${pin.title}” from “${pin.query}”`} onClick={() => void remove(pin)}><Trash size={ICON_SIZE.sm} /></IconButton></div>
        </li>)}
      </ul>
    </section>
  );
}
