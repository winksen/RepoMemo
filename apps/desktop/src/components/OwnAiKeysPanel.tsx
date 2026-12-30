import { useEffect, useState } from "react";
import { KeyIcon as Key, TrashIcon as Trash } from "@phosphor-icons/react";
import { deleteOwnAiKey, getOwnAiKeys, saveOwnAiKey, type OwnAiKeys } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { Dropdown } from "./ui/dropdown";
import { Field } from "./ui/field";
import { ICON_SIZE } from "./ui/icon";
import { Input } from "./ui/input";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

/** A person's own keys for cloud providers (V0.13.66); nothing where the operator does not allow them. */
export function OwnAiKeysPanel({ accessToken }: { accessToken: string }) {
  const [keys, setKeys] = useState<OwnAiKeys | null>(null);
  const [picked, setPicked] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void getOwnAiKeys(accessToken).then(setKeys).catch((error) => showToast("error", apiMessage(error, "Your keys could not be loaded.")));
  }, [accessToken]);

  if (!keys?.allowed || !keys.connections.length) return null;
  const chosen = picked || keys.connections[0].id;

  async function change(work: () => Promise<void>, done: string) {
    setBusy(true);
    try {
      await work();
      setApiKey("");
      setKeys(await getOwnAiKeys(accessToken));
      showToast("success", done);
    } catch (error) { showToast("error", apiMessage(error, "The key could not be changed.")); }
    finally { setBusy(false); }
  }

  return <section className="shared-profile-panel" id="own-ai-keys">
    <PanelHeading description="Your questions are asked and billed with them. Nobody else can use or read them." icon={Key} title="Your own keys" />
    <ul className="shared-personal-memory">{keys.connections.filter((connection) => connection.has_own_key).map((connection) => <li key={connection.id}>
      <span>{connection.name}</span>
      <Button aria-label={`Remove your key for ${connection.name}`} disabled={busy} onClick={() => void change(() => deleteOwnAiKey(accessToken, connection.id), "Your key was removed.")} type="button" variant="secondary"><Trash size={ICON_SIZE.sm} /></Button>
    </li>)}</ul>
    <form onSubmit={(event) => { event.preventDefault(); void change(() => saveOwnAiKey(accessToken, chosen, apiKey), "Your key was saved."); }}>
      <Field label="Provider"><Dropdown aria-label="Provider" onValueChange={setPicked} options={keys.connections.map((connection) => ({ label: connection.name, value: connection.id }))} value={chosen} /></Field>
      <Field hint="It is tried at the provider first, and never shown again." label="API key"><Input autoComplete="off" onChange={(event) => setApiKey(event.target.value)} type="password" value={apiKey} /></Field>
      <Button busy={busy} disabled={!apiKey.trim()} type="submit" variant="main">Save key</Button>
    </form>
  </section>;
}
