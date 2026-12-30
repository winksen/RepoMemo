// CAIRN setup in the personal edition (V0.11.255): the model servers running on this computer, and the two models to add.
import { useEffect, useState } from "react";
import { HardDrivesIcon as HardDrives } from "@phosphor-icons/react";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { desktopServer, localModels, type FoundModels } from "../../lib/desktop";
import { platform } from "../../lib/platform";
import { proposeModels } from "../../lib/proposeModels";
import { addCairnModel, createCairnConnection, listCairnConnections } from "../../lib/sharedApi";
import { apiMessage } from "../format";

export function LocalModelsOffer({ accessToken }: { accessToken: string }) {
  // Nothing is shown outside the personal edition.
  const [found, setFound] = useState<FoundModels[] | null>(null);
  const [adding, setAdding] = useState<string | null>(null);
  const [added, setAdded] = useState<string[]>([]);
  useEffect(() => {
    if (!platform.choosesServer) return;
    let cancelled = false;
    Promise.resolve()
      .then(() => desktopServer.mode())
      .then((mode) => (mode === "local" ? localModels.probe() : null))
      .then((servers) => { if (servers && !cancelled) setFound(servers); }, () => undefined);
    return () => { cancelled = true; };
  }, []);
  if (found === null) return null;

  async function use(server: FoundModels) {
    setAdding(server.base_url);
    try {
      const existing = (await listCairnConnections(accessToken)).find((connection) => connection.base_url === server.base_url);
      const connection = existing ?? (await createCairnConnection(accessToken, { kind: server.kind, name: server.name, base_url: server.base_url, enabled: true, cloud_content_acknowledged: false }));
      const { text, embedding } = proposeModels(server.models);
      if (text) await addCairnModel(accessToken, { connection_id: connection.id, model_id: text, purpose: "text" });
      if (embedding) await addCairnModel(accessToken, { connection_id: connection.id, model_id: embedding, purpose: "embedding" });
      setAdded((current) => [...current, server.base_url]);
      showToast("success", `Added from ${server.name}. Test them under Models.`);
    } catch (error) {
      showToast("error", apiMessage(error, "The models could not be added."));
    } finally {
      setAdding(null);
    }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading icon={HardDrives} title="Models on this computer" />
      {found.length === 0 ? <p className="shared-muted-copy">No model server found. Search, memory and tasks work without one.</p> : null}
      {found.map((server) => {
        const { text, embedding } = proposeModels(server.models);
        const done = added.includes(server.base_url);
        return (
          <p key={server.base_url}>
            <strong>{server.name}</strong>: {[text, embedding].filter(Boolean).join(" and ")}{" "}
            <Button busy={adding === server.base_url} disabled={done || adding !== null} onClick={() => void use(server)} type="button" variant="secondary">{done ? "Added" : "Use these"}</Button>
          </p>
        );
      })}
    </section>
  );
}
