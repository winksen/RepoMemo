// The embedding model that runs in the server (V0.14.107), for workspaces that have no other.
import { useState } from "react";
import { DownloadSimpleIcon as DownloadSimple } from "@phosphor-icons/react";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { cairnAdminKeys } from "../../lib/queryClient";
import { builtInModel, type BuiltInModel } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import { apiMessage } from "../format";

export function BuiltInModelOffer({ accessToken }: { accessToken: string }) {
  const [model, setModel] = useServerState<BuiltInModel | null>({ key: cairnAdminKeys.builtInModel(), fetch: () => builtInModel(accessToken), initial: null });
  const [busy, setBusy] = useState(false);
  if (!model) return null;

  async function change(method: "POST" | "DELETE") {
    setBusy(true);
    try {
      setModel(await builtInModel(accessToken, method));
      showToast("success", method === "POST" ? "Search by meaning is on. Passages get their vectors in the background." : "The model was removed.");
    } catch (error) {
      showToast("error", apiMessage(error, "The model could not be changed."));
    } finally { setBusy(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="Finds passages by meaning without another program" icon={DownloadSimple} title="Built-in search model" />
      <p className="shared-muted-copy">For workspaces with no embedding model. Best in English; one download of {Math.round(model.bytes / 1_000_000)} MB from huggingface.co.</p>
      <Button busy={busy} onClick={() => void change(model.ready ? "DELETE" : "POST")} type="button" variant="secondary">{model.ready ? "Remove" : "Download"}</Button>
    </section>
  );
}
