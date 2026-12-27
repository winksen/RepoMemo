import { useState } from "react";
import { workspaceKeys } from "../lib/queryClient";
import { getSharedDigestSettings, setSharedDigests } from "../lib/sharedApi";
import { useErrorToast } from "../lib/useErrorToast";
import { useServerState } from "../lib/useServerState";
import type { DigestSettings } from "../types";
import { apiMessage } from "../web/format";
import { Checkbox } from "./ui/checkbox";
import { showToast } from "./ui/toast";

/** What describing the files takes, said before it is turned on. */
function cost({ made, total, model, leaves_the_network: leaves, daily_limit: limit }: DigestSettings) {
  if (!model) return "Needs a text model.";
  const left = total - made;
  const calls = left ? `${left.toLocaleString()} ${left === 1 ? "file waits" : "files wait"}, one call to ${model} each` : `All ${total.toLocaleString()} files are described`;
  return `${calls}${limit ? `, at most ${limit.toLocaleString()} a day` : ""}.${leaves ? " Their text leaves your network." : ""}`;
}

/** The switch for descriptions of files (V0.14.109): off until an administrator turns it on. */
export function DigestSetting({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [settings, setSettings, state] = useServerState<DigestSettings | null>({ key: workspaceKeys.digests(workspaceId), fetch: () => getSharedDigestSettings(accessToken, workspaceId), initial: null });
  useErrorToast(state.error, "The setting for descriptions of files could not be loaded.");
  const [busy, setBusy] = useState(false);

  async function change(enabled: boolean) {
    setBusy(true);
    try {
      setSettings(await setSharedDigests(accessToken, workspaceId, enabled));
      showToast("success", enabled ? "Files are described in the background." : "Files are no longer described.");
    } catch (error) {
      showToast("error", apiMessage(error, "The setting could not be saved."));
    } finally { setBusy(false); }
  }

  return <div className="shared-ai-provider-form">
    <Checkbox
      checked={settings?.enabled ?? false}
      description={`A few sentences, the key terms and the questions each document answers.${settings ? ` ${cost(settings)}` : ""}`}
      disabled={!settings || busy || (!settings.model && !settings.enabled)}
      label="Describe files"
      onCheckedChange={(enabled) => void change(enabled)}
    />
  </div>;
}
