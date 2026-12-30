import { useState } from "react";
import { CloudIcon as Cloud, HardDrivesIcon as HardDrives, PencilSimpleIcon as PencilSimple, PlugsIcon as Plugs, PlusIcon as Plus, TrashIcon as Trash } from "@phosphor-icons/react";
import { createCairnConnection, deleteCairnConnection, listCairnConnections, setCairnConnectionAcknowledgement, testCairnConnection, updateCairnConnection } from "../../lib/sharedApi";
import { cairnAdminKeys } from "../../lib/queryClient";
import type { CairnConnection } from "../../types";
import { ActionMenu } from "../../components/ui/action-menu";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { Checkbox } from "../../components/ui/checkbox";
import { ConfirmDialog } from "../../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Combobox } from "../../components/ui/combobox";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { ICON_SIZE } from "../../components/ui/icon";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { SkeletonTable } from "../../components/ui/skeleton";
import { showToast } from "../../components/ui/toast";
import { Table } from "../../components/ui/table";
import { apiMessage, formatTime } from "../format";
import { useSystemData } from "../system/shared";
import { formatDateValue } from "../../lib/locale";
import { keyOfAnother, PROVIDERS, providerAt } from "../../lib/providers";

/** The providers of the shared list, then any other address. An OpenAI-compatible one is a connection at the provider's own address. */
const LISTED = PROVIDERS.filter((provider) => provider.kind === "openai_compatible");
const CHOICES = [...PROVIDERS.map((provider) => ({ description: `${provider.place === "cloud" ? "Cloud" : "Local"} · run by ${provider.runs}`, label: provider.name, value: provider.id })), { description: "Another provider or a server of yours, by its address", label: "Other (OpenAI-compatible)", value: "openai_compatible" }];

export interface Draft {
  id: string | null;
  version: number | null;
  kind: string;
  name: string;
  baseUrl: string;
  apiKey: string;
  keyWorkspace: string;
  keyEndsOn: string;
  enabled: boolean;
  acknowledged: boolean;
  hadKey: boolean;
}

export const BLANK: Draft = { id: null, version: null, kind: "ollama", name: "", baseUrl: "", apiKey: "", keyWorkspace: "", keyEndsOn: "", enabled: true, acknowledged: false, hadKey: false };

/** The provider the dialog shows for a draft: a listed one by its address, any other by its kind. */
function providerOf(draft: Draft): string {
  return LISTED.find((provider) => draft.kind === provider.kind && provider.base_url === draft.baseUrl)?.id ?? draft.kind;
}

/** Another provider is another address: the key and the confirmation given for the one before do not carry over. */
export function withProvider(draft: Draft, id: string): Draft {
  const listed = LISTED.find((provider) => provider.id === id);
  const named = draft.name.trim() !== "" && !LISTED.some((provider) => provider.name === draft.name);
  return { ...draft, kind: listed?.kind ?? id, name: named ? draft.name : listed?.name ?? "", baseUrl: listed?.base_url ?? "", apiKey: "", keyWorkspace: "", acknowledged: false };
}

/** What the key is for and where it is made (V0.13.5). */
export function KeyHint({ draft }: { draft: Draft }) {
  const provider = providerAt(draft.kind, draft.baseUrl);
  const other = keyOfAnother(draft.apiKey, provider);
  if (other) return <>This looks like a key of {other.name}, not of {provider?.name}. Choose {other.name} as the provider, or enter another key.</>;
  return <>{draft.hadKey ? "A key is saved. Leave empty to keep it; it is only sent to the address it was saved for." : "Sent only to this address."}{provider?.key_page ? <> <a href={provider.key_page} rel="noreferrer" target="_blank">Make a key at {provider.runs.split(",")[0]}</a>. {provider.key_help}</> : null}{provider ? null : " For a gateway, enter its headers as Name: value; Name: value."}</>;
}

/** What the provider says it does with what it gets (V0.13.73), beside the confirmation. */
export function Terms({ draft }: { draft: Draft }) {
  const terms = providerAt(draft.kind, draft.baseUrl)?.terms;
  if (!terms) return <p className="shared-muted-copy">RepoMemo has not read this provider's terms. Read what it keeps, and whether it trains on it, before you confirm.</p>;
  return <p className="shared-muted-copy">{terms.says} <a href={terms.url} rel="noreferrer" target="_blank">Its terms</a>, read on {formatDateValue(`${terms.read}T12:00:00`)}. They may have changed.</p>;
}

/** What a key may need beside itself, for the providers whose keys can serve more than one workspace or project. */
const ACCOUNTS: Record<string, { label: string; hint: string } | undefined> = {
  claude: { label: "Workspace ID", hint: "Only for a key made for the whole organization. It starts with wrkspc_." },
  gpt: { label: "Project or organization ID", hint: "Only for an older key that has several. It starts with proj_ or org-." },
};

/** A server of one's own is on no list the product comes with, so its host has to be allowed first (V0.13.53). */
function addressHint(draft: Draft): string {
  if (draft.kind === "ollama") return "Leave empty for the Ollama on this machine.";
  if (providerAt(draft.kind, draft.baseUrl)?.place === "local") return "Its usual address. The server's operator adds the host to REPOMEMO_AI_ALLOWED_HOSTS first.";
  return "For example https://api.example.com/v1.";
}

/** A listed cloud provider has one address, which the list gives; the others are asked for theirs. */
function asksAddress(draft: Draft): boolean {
  return providerAt(draft.kind, draft.baseUrl)?.place !== "cloud";
}

/** The connections to model servers: the first half of the model catalog (V0.9.76). The key is write-only. */
export function ConnectionsPanel({ accessToken, canChange }: { accessToken: string; canChange: boolean }) {
  const [connections, isLoading, reload] = useSystemData<CairnConnection[]>(cairnAdminKeys.connections(), () => listCairnConnections(accessToken), { failure: "The connections could not be loaded." });
  const [draft, setDraft] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<CairnConnection | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  async function save() {
    if (!draft) return;
    setIsBusy(true);
    try {
      const body = { kind: draft.kind, name: draft.name, base_url: draft.baseUrl || undefined, api_key: draft.apiKey ? draft.apiKey : undefined, key_workspace: draft.keyWorkspace, key_ends_on: draft.keyEndsOn, enabled: draft.enabled, cloud_content_acknowledged: draft.acknowledged };
      if (draft.id) await updateCairnConnection(accessToken, draft.id, { ...body, expected_version: draft.version ?? 0 });
      else await createCairnConnection(accessToken, body);
      showToast("success", draft.id ? `${draft.name} was saved.` : `${draft.name} was added.`);
      setDraft(null);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The connection could not be saved.")); }
    finally { setIsBusy(false); }
  }

  async function test(connection: CairnConnection) {
    try {
      const report = await testCairnConnection(accessToken, connection.id);
      showToast(report.reachable && report.key_accepted !== false ? "success" : "error", `${connection.name}: ${report.message}${report.reachable && report.key_accepted !== false ? "" : " See \u201cWhen it does not work\u201d in docs/AI_PROVIDERS.md."}`);
    } catch (error) { showToast("error", apiMessage(error, "The connection could not be tested.")); }
  }

  async function acknowledge(connection: CairnConnection, acknowledged: boolean) {
    try {
      await setCairnConnectionAcknowledgement(accessToken, connection.id, acknowledged);
      showToast("success", acknowledged ? `${connection.name} is confirmed: what CAIRN sends there leaves your network.` : `${connection.name} is turned off until it is confirmed again.`);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The confirmation could not be changed.")); }
  }

  async function remove() {
    if (!removing) return;
    try {
      await deleteCairnConnection(accessToken, removing.id);
      showToast("success", `${removing.name} was deleted.`);
      setRemoving(null);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The connection could not be deleted.")); setRemoving(null); }
  }

  const cloud = draft?.kind === "openrouter" || (draft?.kind === "openai_compatible" && draft.baseUrl.trim() !== "" && !/^https?:\/\/(localhost|127\.|10\.|192\.168\.|\[::1\])/i.test(draft.baseUrl.trim()));
  const account = draft ? ACCOUNTS[providerAt(draft.kind, draft.baseUrl)?.id ?? ""] : undefined;
  return <section className="shared-settings-group">
    <PanelHeading actions={canChange ? <Button onClick={() => setDraft({ ...BLANK })} type="button" variant="main"><Plus size={ICON_SIZE.md} /> Add connection</Button> : undefined} description={connections ? `${connections.length} connection${connections.length === 1 ? "" : "s"}` : undefined} icon={Plugs} title="Connections" />
    {connections ? connections.length ? <Table className="rm-dense-table">
      <thead><tr><th scope="col">Name</th><th scope="col">Provider</th><th scope="col">Address</th><th scope="col">Where</th><th scope="col">Key</th><th scope="col">State</th><th scope="col"><span className="sr-only">Actions</span></th></tr></thead>
      <tbody>{connections.map((connection) => <tr key={connection.id}>
        <th scope="row">{connection.name}<small className="shared-muted-copy"> · changed {formatTime(connection.updated_at)}</small></th>
        <td>{providerAt(connection.kind, connection.base_url)?.name ?? "Other (OpenAI-compatible)"}</td>
        <td><code>{connection.base_url}</code></td>
        <td><Badge icon={connection.locality === "cloud" ? <Cloud size={ICON_SIZE.sm} /> : <HardDrives size={ICON_SIZE.sm} />}>{connection.locality === "cloud" ? "Cloud" : "Local"}</Badge></td>
        <td>{connection.has_key ? <>Set{connection.key_ends_on ? <small className="shared-muted-copy"> · ends {connection.key_ends_on}</small> : null}</> : <span className="shared-muted-copy">None</span>}</td>
        <td>{connection.enabled ? "On" : <span className="shared-muted-copy">Off</span>}{connection.locality === "cloud" && !connection.cloud_acknowledged_at ? <small className="shared-muted-copy"> · not confirmed</small> : null}</td>
        <td>{canChange ? <ActionMenu items={[
          { label: "Test connection", icon: <Plugs size={ICON_SIZE.sm} />, onSelect: () => void test(connection) },
          { label: "Edit", icon: <PencilSimple size={ICON_SIZE.sm} />, onSelect: () => setDraft({ id: connection.id, version: connection.version, kind: connection.kind, name: connection.name, baseUrl: connection.base_url, apiKey: "", keyWorkspace: connection.key_workspace ?? "", keyEndsOn: connection.key_ends_on ?? "", enabled: connection.enabled, acknowledged: Boolean(connection.cloud_acknowledged_at), hadKey: connection.has_key }) },
          ...(connection.locality === "cloud" ? [connection.cloud_acknowledged_at
            ? { label: "Withdraw cloud confirmation", icon: <Cloud size={ICON_SIZE.sm} />, onSelect: () => void acknowledge(connection, false), destructive: true }
            : { label: "Confirm cloud use", icon: <Cloud size={ICON_SIZE.sm} />, onSelect: () => void acknowledge(connection, true) }] : []),
          { label: "Delete", icon: <Trash size={ICON_SIZE.sm} />, onSelect: () => setRemoving(connection), destructive: true },
        ]} label={`Actions for ${connection.name}`} /> : null}</td>
      </tr>)}</tbody>
    </Table> : <EmptyState description={canChange ? "Add the server CAIRN's models run on: Ollama on a machine of yours, or Claude, GPT, Gemini, Kimi and others with a key." : "A CAIRN administrator adds them."} icon={<Plugs size={25} />} title="No connection yet" /> : isLoading ? <SkeletonTable label="Loading the connections" /> : null}
    <Dialog description="The address must be on a host the server allows. The key is never shown again." footer={<><DialogCancel onClick={() => setDraft(null)} /><Button busy={isBusy} disabled={!draft?.name.trim()} type="submit" variant="main">{draft?.id ? "Save connection" : "Add connection"}</Button></>} onClose={() => setDraft(null)} onSubmit={() => void save()} open={Boolean(draft)} title={draft?.id ? "Edit connection" : "Add connection"}>
      {draft ? <>
        <Field label="Provider"><Combobox aria-label="Provider" disabled={Boolean(draft.id)} emptyLabel="No provider has that name. Choose Other for its address." onValueChange={(value) => setDraft(withProvider(draft, value))} options={CHOICES} value={providerOf(draft)} /></Field>
        <Field label="Name"><Input autoComplete="off" onChange={(event) => setDraft({ ...draft, name: event.target.value })} value={draft.name} /></Field>
        {asksAddress(draft) ? <Field hint={addressHint(draft)} label="Address"><Input autoComplete="off" onChange={(event) => setDraft({ ...draft, baseUrl: event.target.value, acknowledged: false })} value={draft.baseUrl} /></Field> : null}
        <Field hint={<KeyHint draft={draft} />} label="API key"><Input autoComplete="off" onChange={(event) => setDraft({ ...draft, apiKey: event.target.value })} type="password" value={draft.apiKey} /></Field>
        {account ? <Field hint={account.hint} label={account.label}><Input autoComplete="off" onChange={(event) => setDraft({ ...draft, keyWorkspace: event.target.value })} value={draft.keyWorkspace} /></Field> : null}
        {draft.apiKey || draft.hadKey ? <Field hint="Optional. System administration reminds you a week before." label="The key ends on"><Input onChange={(event) => setDraft({ ...draft, keyEndsOn: event.target.value })} type="date" value={draft.keyEndsOn} /></Field> : null}
        <Checkbox checked={draft.enabled} label="On" onCheckedChange={(enabled) => setDraft({ ...draft, enabled })} />
        {cloud ? <Checkbox checked={draft.acknowledged} description={providerAt(draft.kind, draft.baseUrl)?.caution ?? "Needed before a connection at this address can be on."} label="What CAIRN sends to this address leaves my network" onCheckedChange={(acknowledged) => setDraft({ ...draft, acknowledged })} /> : null}
        {cloud ? <Terms draft={draft} /> : null}
      </> : null}
    </Dialog>
    <ConfirmDialog action="Delete connection" danger description="Its models that nothing uses are removed with it. A connection with a model in use cannot be deleted." onCancel={() => setRemoving(null)} onConfirm={() => void remove()} open={Boolean(removing)} title={`Delete ${removing?.name ?? "the connection"}?`} />
  </section>;
}
