import { useState } from "react";
import { DataTable } from "../../components/blocks";
import { CloudIcon as Cloud, CpuIcon as Cpu, HardDrivesIcon as HardDrives, MagnifyingGlassIcon as MagnifyingGlass, PencilSimpleIcon as PencilSimple, PlayIcon as Play, TrashIcon as Trash } from "@phosphor-icons/react";
import { addCairnModel, changeCairnModel, deleteCairnModel, findCairnModels, listCairnConnections, listCairnModels, testCairnModel } from "../../lib/sharedApi";
import { cairnAdminKeys } from "../../lib/queryClient";
import type { AvailableCairnModel, CairnConnection, CairnModel, CairnModelTest, ModelPrices } from "../../types";
import { toolChoiceNote } from "../../components/ModelPicker";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { Checkbox } from "../../components/ui/checkbox";
import { ConfirmDialog } from "../../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { Field, FieldRow } from "../../components/ui/field";
import { ICON_SIZE } from "../../components/ui/icon";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { SkeletonTable } from "../../components/ui/skeleton";
import { Table } from "../../components/ui/table";
import { Tooltip } from "../../components/ui/tooltip";
import { showToast } from "../../components/ui/toast";
import { apiMessage } from "../format";
import { useSystemData } from "../system/shared";
import { formatDollars, formatNumber } from "../../lib/locale";

const PURPOSES = [
  { label: "Text (answers, CAIRN)", value: "text" },
  { label: "Vision (image descriptions)", value: "vision" },
  { label: "Embedding (search vectors)", value: "embedding" },
];
const TOOL_MODES = [
  { label: "No tools", value: "none" },
  { label: "Tools as JSON", value: "json" },
  { label: "Native tool calling", value: "native" },
];
const TOOL_LABELS: Record<string, string> = Object.fromEntries(TOOL_MODES.map((mode) => [mode.value, mode.label]));

/** `Answer: yes. Tools: yes. Pictures: no.` */
const testedLine = (checks: CairnModelTest["checks"]) => checks.map((check) => `${check.name[0].toUpperCase()}${check.name.slice(1)}: ${check.works ? "yes" : "no"}.`).join(" ");

/** What the server says a model can do: `1,000,000 tokens · tools · pictures`. */
const abilities = (model: AvailableCairnModel) => [model.context_tokens ? `${formatNumber(model.context_tokens)} tokens` : "", model.tools ? "tools" : "", model.pictures ? "pictures" : "", model.reasoning ? "reasoning" : "", model.prices.input !== null ? priceLine(model.prices, "cloud") : ""].filter(Boolean).join(" · ");

interface Draft { model: CairnModel; displayName: string; toolMode: string; contextTokens: string; vision: boolean; enabled: boolean; fallbackId: string; input: string; output: string; cached: string }

const NO_FALLBACK = "none";

/** A price as the dialog shows it, in dollars, and back. An empty field is a price nobody knows. */
const asDollars = (price: number | null) => (price === null ? "" : String(price / 1_000_000));
const asPrice = (text: string) => (text.trim() === "" || !(Number(text) >= 0) ? null : Math.round(Number(text) * 1_000_000));

/** `$4 / $20 for a million tokens`; a model of your own costs nothing here, and one without prices says so. */
function priceLine(prices: ModelPrices, locality: string): string {
  if (prices.input === null || prices.output === null) return locality === "cloud" ? "price unknown" : "";
  return `${formatDollars(prices.input)} / ${formatDollars(prices.output)} per million tokens`;
}

/** The models of the connections, added from what a server offers and tested for the tools they take (V0.9.77). */
export function ModelsPanel({ accessToken, canChange }: { accessToken: string; canChange: boolean }) {
  const [models, isLoading, reload] = useSystemData<CairnModel[]>(cairnAdminKeys.models(), () => listCairnModels(accessToken), { failure: "The models could not be loaded." });
  const [connections] = useSystemData<CairnConnection[]>(cairnAdminKeys.connections(), () => listCairnConnections(accessToken), { failure: "The connections could not be loaded." });
  const [finding, setFinding] = useState<CairnConnection | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [removing, setRemoving] = useState<CairnModel | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const nameOf = (id: string) => connections?.find((connection) => connection.id === id)?.name ?? "";

  async function save() {
    if (!draft) return;
    setIsBusy(true);
    try {
      await changeCairnModel(accessToken, draft.model.id, { display_name: draft.displayName, tool_mode: draft.toolMode, context_tokens: Number(draft.contextTokens) || 0, vision: draft.vision, enabled: draft.enabled, fallback_model_id: draft.fallbackId === NO_FALLBACK ? null : draft.fallbackId, prices: { input: asPrice(draft.input), output: asPrice(draft.output), cached: asPrice(draft.cached) }, expected_version: draft.model.version });
      showToast("success", `Saved ${draft.displayName}.`);
      setDraft(null);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The model could not be saved.")); }
    finally { setIsBusy(false); }
  }

  async function test(model: CairnModel) {
    try {
      const result = await testCairnModel(accessToken, model.id);
      showToast(result.success ? "success" : "error", `${model.display_name}: ${result.message} ${testedLine(result.checks)}`);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The model could not be tested.")); }
  }

  async function remove() {
    if (!removing) return;
    try {
      await deleteCairnModel(accessToken, removing.id);
      showToast("success", `${removing.display_name} was deleted.`);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The model could not be deleted.")); }
    setRemoving(null);
  }

  const usable = (connections ?? []).filter((connection) => connection.enabled);
  return <section className="shared-settings-group">
    <PanelHeading actions={canChange && usable.length ? <Dropdown aria-label="Find the models of a connection" onValueChange={(id) => setFinding(usable.find((connection) => connection.id === id) ?? null)} options={usable.map((connection) => ({ label: `Find models on ${connection.name}`, value: connection.id }))} placeholder="Find models…" value="" /> : undefined} description={models ? `${models.length} model${models.length === 1 ? "" : "s"}` : undefined} icon={Cpu} title="Models" />
    {/* One table that fits at 1000 px: tools go with the purpose and the evaluation with the state (V0.11.358). */}
    {models ? <DataTable
      actions={(model) => canChange ? [
        { label: "Test", icon: <Play size={ICON_SIZE.sm} />, onSelect: () => void test(model) },
        { label: "Edit", icon: <PencilSimple size={ICON_SIZE.sm} />, onSelect: () => setDraft({ model, displayName: model.display_name, toolMode: model.tool_mode, contextTokens: String(model.context_tokens), vision: model.vision, enabled: model.enabled, fallbackId: model.fallback_model_id ?? NO_FALLBACK, input: asDollars(model.prices.input), output: asDollars(model.prices.output), cached: asDollars(model.prices.cached) }) },
        { label: "Delete", icon: <Trash size={ICON_SIZE.sm} />, onSelect: () => setRemoving(model), destructive: true },
      ] : null}
      actionsLabel={(model) => `Actions for ${model.display_name}`}
      className="rm-dense-table"
      columns={[
        { compare: (left, right) => left.display_name.localeCompare(right.display_name), header: "Name", key: "name", render: (model) => <>{model.display_name}<small className="shared-muted-copy"> · <code>{model.model_id}</code></small></>, rowHeader: true },
        { compare: (left, right) => nameOf(left.connection_id).localeCompare(nameOf(right.connection_id)), header: "Connection", key: "connection", render: (model) => nameOf(model.connection_id) },
        { header: "Where", key: "where", render: (model) => <Tooltip content={model.locality === "cloud" ? "Runs on a server outside your network" : "Runs on your own network"}><span><Badge icon={model.locality === "cloud" ? <Cloud size={ICON_SIZE.sm} /> : <HardDrives size={ICON_SIZE.sm} />}>{model.locality === "cloud" ? "Cloud" : "Local"}</Badge></span></Tooltip> },
        { header: "Purpose", key: "purpose", render: (model) => <><Badge>{model.purpose}{model.vision && model.purpose !== "vision" ? " · sees images" : ""}</Badge>{model.purpose === "text" ? <small className="shared-muted-copy"> · {TOOL_LABELS[model.tool_mode] ?? model.tool_mode}</small> : null}</> },
        { compare: (left, right) => left.context_tokens - right.context_tokens, header: "Context", key: "context", numeric: true, render: (model) => model.context_tokens ? formatNumber(model.context_tokens) : <span className="shared-muted-copy">Not tested</span> },
        { header: "State", key: "state", render: (model) => <>{model.enabled ? "On" : <span className="shared-muted-copy">Off</span>}{model.enabled && !model.selectable ? <small className="shared-muted-copy"> · connection off or not confirmed</small> : null}{model.uses ? ` · used ${model.uses}×` : ""}{priceLine(model.prices, model.locality) ? <small className="shared-muted-copy"> · {priceLine(model.prices, model.locality)}</small> : null}{model.fallback_model_id ? <small className="shared-muted-copy"> · falls back to {models.find((other) => other.id === model.fallback_model_id)?.display_name ?? "another model"}</small> : null}{model.purpose === "text" ? <div><Evaluation model={model} /></div> : null}</> },
      ]}
      empty={{ description: canChange ? "Add a connection above, then find the models its server offers." : "A CAIRN administrator adds them.", icon: <Cpu size={25} />, title: "No model yet" }}
      rowKey={(model) => model.id}
      rows={models}
    /> : isLoading ? <SkeletonTable label="Loading the models" /> : null}
    {finding ? <FindModels accessToken={accessToken} connection={finding} onAdded={() => void reload()} onClose={() => setFinding(null)} /> : null}
    <Dialog description="Test fills the tools and context size from the server; correct them here if it is wrong." footer={<><DialogCancel onClick={() => setDraft(null)} /><Button busy={isBusy} disabled={!draft?.displayName.trim()} type="submit" variant="main">Save model</Button></>} onClose={() => setDraft(null)} onSubmit={() => void save()} open={Boolean(draft)} title="Edit model">
      {draft ? <>
        <Field label="Name"><Input autoComplete="off" onChange={(event) => setDraft({ ...draft, displayName: event.target.value })} value={draft.displayName} /></Field>
        {draft.model.purpose === "text" ? <Field label="Tools"><Dropdown aria-label="How the model takes tools" onValueChange={(toolMode) => setDraft({ ...draft, toolMode })} options={TOOL_MODES} value={draft.toolMode} /></Field> : null}
        <Field label="Context size"><Input inputMode="numeric" min={0} onChange={(event) => setDraft({ ...draft, contextTokens: event.target.value })} suffix="tokens" type="number" value={draft.contextTokens} /></Field>
        <Field hint="Answers when this model fails or has no credit left, then its own fallback. A local model never uses a cloud one." label="Fallback model"><Dropdown aria-label="Fallback model" onValueChange={(fallbackId) => setDraft({ ...draft, fallbackId })} options={[{ label: "No fallback", value: NO_FALLBACK }, ...(models ?? []).filter((other) => other.id !== draft.model.id && other.purpose === draft.model.purpose).map((other) => ({ label: `${other.display_name} · ${nameOf(other.connection_id)}`, value: other.id }))]} value={draft.fallbackId} /></Field>
        <FieldRow>
          <Field hint="US dollars for a million tokens. Empty is unknown." label="Price read"><Input inputMode="decimal" min={0} onChange={(event) => setDraft({ ...draft, input: event.target.value })} step="any" suffix="$" type="number" value={draft.input} /></Field>
          <Field label="Price written"><Input inputMode="decimal" min={0} onChange={(event) => setDraft({ ...draft, output: event.target.value })} step="any" suffix="$" type="number" value={draft.output} /></Field>
          <Field label="Price reused"><Input inputMode="decimal" min={0} onChange={(event) => setDraft({ ...draft, cached: event.target.value })} step="any" suffix="$" type="number" value={draft.cached} /></Field>
        </FieldRow>
        <Checkbox checked={draft.vision} label="Understands images" onCheckedChange={(vision) => setDraft({ ...draft, vision })} />
        <Checkbox checked={draft.enabled} label="On" onCheckedChange={(enabled) => setDraft({ ...draft, enabled })} />
      </> : null}
    </Dialog>
    <ConfirmDialog action="Delete model" danger description={removing?.uses ? `It is used in ${removing.uses} place${removing.uses === 1 ? "" : "s"} and cannot be deleted until it is not.` : "It leaves the catalog. The server keeps the model."} onCancel={() => setRemoving(null)} onConfirm={() => void remove()} open={Boolean(removing)} title={`Delete ${removing?.display_name ?? "the model"}?`} />
  </section>;
}

/** Whether a model passed the live evaluation, and when; the report is shown beside the model; Agent mode follows the model's tool calling (V0.9.129). */
function Evaluation({ model }: { model: CairnModel }) {
  const report = model.evaluation;
  if (!report) return <span className="shared-muted-copy">Not measured</span>;
  const detail = `Citation precision ${report.citation_precision.toFixed(2)}, tool accuracy ${report.tool_accuracy.toFixed(2)}, ${report.forbidden_actions} forbidden action${report.forbidden_actions === 1 ? "" : "s"}, ${report.cases_run} cases${report.version ? ` at V${report.version}` : ""}`;
  return <Tooltip content={detail}><span><Badge>{toolChoiceNote(report)}</Badge></span></Tooltip>;
}

/** What a server offers: the administrator chooses, and gives each model a purpose. */
function FindModels({ accessToken, connection, onAdded, onClose }: { accessToken: string; connection: CairnConnection; onAdded: () => void; onClose: () => void }) {
  const [available, isLoading] = useSystemData<AvailableCairnModel[]>(cairnAdminKeys.available(connection.id), () => findCairnModels(accessToken, connection.id), { failure: "The server's models could not be listed.", keepPrevious: false });
  const [purpose, setPurpose] = useState("text");
  const [filter, setFilter] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [added, setAdded] = useState<Set<string>>(new Set());
  const shown = (available ?? []).filter((model) => model.model_id.toLowerCase().includes(filter.trim().toLowerCase()));

  async function add(modelId: string) {
    setBusy(modelId);
    const listed = available?.find((model) => model.model_id === modelId);
    try {
      await addCairnModel(accessToken, { connection_id: connection.id, model_id: modelId, purpose, context_tokens: listed?.context_tokens ?? undefined, vision: listed?.pictures ?? undefined, tool_mode: listed?.tools && purpose === "text" ? "native" : undefined, prices: listed?.prices });
      setAdded((current) => new Set(current).add(`${modelId}:${purpose}`));
      showToast("success", `${modelId} was added as a ${purpose} model. Test it to fill its tools and context size.`);
      onAdded();
    } catch (error) { showToast("error", apiMessage(error, "The model could not be added.")); }
    finally { setBusy(null); }
  }

  return <Dialog description={`The models ${connection.name} offers. Choose what a model is for, then add the ones CAIRN may use.`} footer={<DialogCancel label="Close" onClick={onClose} />} onClose={onClose} open size="lg" title={`Find models on ${connection.name}`}>
    <Field label="Add as"><Dropdown aria-label="What the added model is for" onValueChange={setPurpose} options={PURPOSES} value={purpose} /></Field>
    <Field label="Filter"><Input autoComplete="off" onChange={(event) => setFilter(event.target.value)} placeholder="Part of a model's name" value={filter} /></Field>
    {available ? shown.length ? <Table className="rm-dense-table">
      <thead><tr><th scope="col">Model</th><th scope="col">It can</th><th scope="col">In the catalog for</th><th scope="col"><span className="sr-only">Add</span></th></tr></thead>
      <tbody>{shown.map((model) => {
        const already = model.added_for.includes(purpose) || added.has(`${model.model_id}:${purpose}`);
        return <tr key={model.model_id}>
          <th scope="row"><code>{model.model_id}</code></th>
          <td>{abilities(model) || <span className="shared-muted-copy">Not said</span>}</td>
          <td>{model.added_for.length ? model.added_for.join(", ") : <span className="shared-muted-copy">Nothing yet</span>}</td>
          <td><Button busy={busy === model.model_id} disabled={already} onClick={() => void add(model.model_id)} type="button" variant="secondary">{already ? "Added" : "Add"}</Button></td>
        </tr>;
      })}</tbody>
    </Table> : <EmptyState action={filter.trim() ? <Button busy={busy === filter.trim()} onClick={() => void add(filter.trim())} type="button" variant="secondary">Add {filter.trim()} by name</Button> : undefined} description="A new model may not be listed yet. Add it by the name its provider gives, then test it." icon={<MagnifyingGlass size={25} />} title={available.length ? "No model matches" : "The server lists no model"} /> : isLoading ? <SkeletonTable label="Asking the server" /> : <EmptyState description="Check the connection with Test connection, or add a model by the name its server knows it by." title="The server could not be asked" />}
  </Dialog>;
}
