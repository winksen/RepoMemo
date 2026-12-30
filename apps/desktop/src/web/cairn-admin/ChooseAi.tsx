// CAIRN setup on a server without a model (V0.13.83): what AI to use, a cloud provider with a key connected in one go.
import { useState } from "react";
import { CloudIcon as Cloud, HardDrivesIcon as HardDrives, ProhibitIcon as Prohibit } from "@phosphor-icons/react";
import { Button } from "../../components/ui/button";
import { Checkbox } from "../../components/ui/checkbox";
import { Combobox } from "../../components/ui/combobox";
import { Field } from "../../components/ui/field";
import { ICON_SIZE } from "../../components/ui/icon";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { PROVIDERS } from "../../lib/providers";
import { proposeModels } from "../../lib/proposeModels";
import { cairnAdminKeys } from "../../lib/queryClient";
import { addCairnModel, createCairnConnection, deleteCairnConnection, findCairnModels, getOrganizationCairn, listCairnModels, listSharedOrganizations, saveOrganizationCairn, testCairnModel } from "../../lib/sharedApi";
import type { AvailableCairnModel, CairnConnection, CairnModel } from "../../types";
import { apiMessage } from "../format";
import { useSystemData } from "../system/shared";
import { BLANK, KeyHint, Terms, withProvider } from "./ConnectionsPanel";

const CLOUDS = PROVIDERS.filter((provider) => provider.place === "cloud" && provider.key_page).map((provider) => ({ label: provider.name, value: provider.id }));

export function ChooseAi({ accessToken, onOpenModels }: { accessToken: string; onOpenModels?: () => void }) {
  const [models, , reload] = useSystemData<CairnModel[]>(cairnAdminKeys.models(), () => listCairnModels(accessToken), { failure: "The models could not be loaded.", silentError: true });
  const [providerId, setProviderId] = useState("claude");
  const [draft, setDraft] = useState(() => withProvider({ ...BLANK }, "claude"));
  const [found, setFound] = useState<{ connection: CairnConnection; models: AvailableCairnModel[] } | null>(null);
  const [modelId, setModelId] = useState("");
  const [isBusy, setIsBusy] = useState(false);
  if (!models || models.some((model) => model.purpose === "text")) return null;

  async function connect() {
    setIsBusy(true);
    let connection: CairnConnection | null = null;
    try {
      connection = await createCairnConnection(accessToken, { kind: draft.kind, name: draft.name, base_url: draft.baseUrl || undefined, api_key: draft.apiKey, enabled: true, cloud_content_acknowledged: draft.acknowledged });
      setFound({ connection, models: await findCairnModels(accessToken, connection.id) });
      setDraft({ ...draft, apiKey: "" });
    } catch (error) {
      // A connection whose key does not work is not left behind.
      if (connection) await deleteCairnConnection(accessToken, connection.id).catch(() => undefined);
      showToast("error", apiMessage(error, "The provider could not be connected."));
    } finally { setIsBusy(false); }
  }

  async function use() {
    if (!found) return;
    setIsBusy(true);
    try {
      const listed = found.models.find((model) => model.model_id === modelId);
      const model = await addCairnModel(accessToken, { connection_id: found.connection.id, model_id: modelId, purpose: "text", context_tokens: listed?.context_tokens ?? undefined, vision: listed?.pictures ?? undefined, tool_mode: listed?.tools ? "native" : undefined, prices: listed?.prices });
      const report = await testCairnModel(accessToken, model.id);
      // An organization that already chose keeps its choice.
      for (const organization of await listSharedOrganizations(accessToken)) {
        const settings = await getOrganizationCairn(accessToken, organization.id);
        if (settings.version > 0) continue;
        await saveOrganizationCairn(accessToken, organization.id, { enabled_model_ids: [model.id], default_model_id: model.id, agent_mode: settings.agent_mode, model_roles: settings.model_roles, guardrails: settings.guardrails, expected_version: settings.version });
      }
      showToast(report.success ? "success" : "error", report.success ? `${modelId} answers. Next, review the brief of each workspace below.` : `${modelId} was added but did not answer: ${report.message}`);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The model could not be used.")); }
    finally { setIsBusy(false); }
  }

  return <section className="shared-settings-group">
    <PanelHeading description="CAIRN has no model yet. You can change this at any time." icon={Cloud} title="Choose your AI" />
    <h3><HardDrives size={ICON_SIZE.md} /> On your network</h3>
    <p className="shared-muted-copy">Ollama, vLLM and others on a machine of yours. Nothing leaves, and a good graphics card helps.</p>
    {onOpenModels ? <Button onClick={onOpenModels} type="button" variant="secondary">Add your server</Button> : null}
    <h3><Cloud size={ICON_SIZE.md} /> A provider, with a key you have</h3>
    <p className="shared-muted-copy">The strongest models. Questions and the passages that answer them go to the provider, which bills the key.</p>
    {found ? <form onSubmit={(event) => { event.preventDefault(); void use(); }}>
      <Field hint="The provider's own page compares them. You can add others later." label="Model"><Combobox aria-label="Model" emptyLabel="No model has that name." onValueChange={setModelId} options={found.models.filter((model) => proposeModels([model.model_id]).text).map((model) => ({ label: model.model_id, value: model.model_id }))} value={modelId} /></Field>
      <Button busy={isBusy} disabled={!modelId} type="submit" variant="main">Use this model</Button>
    </form> : <form onSubmit={(event) => { event.preventDefault(); void connect(); }}>
      <Field label="Provider"><Combobox aria-label="Provider" emptyLabel="No provider has that name." onValueChange={(id) => { setProviderId(id); setDraft(withProvider({ ...BLANK }, id)); }} options={CLOUDS} value={providerId} /></Field>
      <Field hint={<KeyHint draft={draft} />} label="API key"><Input autoComplete="off" onChange={(event) => setDraft({ ...draft, apiKey: event.target.value })} type="password" value={draft.apiKey} /></Field>
      <Checkbox checked={draft.acknowledged} label="What CAIRN sends to this provider leaves my network" onCheckedChange={(acknowledged) => setDraft({ ...draft, acknowledged })} />
      <Terms draft={draft} />
      <Button busy={isBusy} disabled={!draft.apiKey.trim() || !draft.acknowledged} type="submit" variant="main">Connect</Button>
    </form>}
    <h3><Prohibit size={ICON_SIZE.md} /> None</h3>
    <p className="shared-muted-copy">There is nothing to do. Files, search by words, memory and tasks work without a model.</p>
  </section>;
}
