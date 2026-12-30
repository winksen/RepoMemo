import { CheckIcon as Check, PencilIcon as Pencil, TrashIcon as Trash } from "@phosphor-icons/react";
import { SegmentedControl } from "../../components/ui/segmented-control";
import { Badge } from "../../components/ui/badge";
import { DataTable } from "../../components/blocks";
import { useMemo, useState } from "react";
import { Button } from "../../components/ui/button";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { SearchField } from "../../components/ui/search-field";
import { Textarea } from "../../components/ui/textarea";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { approveSharedGlossaryTerm, createSharedGlossaryTerm, deleteSharedGlossaryTerm, getSharedGlossary, suggestSharedGlossary, updateSharedGlossaryTerm } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import type { GlossaryTerm } from "../../types";
import { apiMessage } from "../format";
import { GLOSSARY_DEFINITION_CHARS, SHORT_NAME_CHARS } from "../../lib/limits";

/** The approved terms that match a search, by the first letter of their name, and the proposals that match it. */
export function groupGlossary(terms: GlossaryTerm[], query: string): { letters: { letter: string; terms: GlossaryTerm[] }[]; proposed: GlossaryTerm[] } {
  const wanted = query.trim().toLowerCase();
  const matches = (term: GlossaryTerm) => !wanted || [term.term, term.definition, ...term.synonyms].some((text) => text.toLowerCase().includes(wanted));
  const byName = (left: GlossaryTerm, right: GlossaryTerm) => left.term.localeCompare(right.term, undefined, { sensitivity: "base" });
  const approved = terms.filter((term) => term.state === "approved" && matches(term)).sort(byName);
  const letters: { letter: string; terms: GlossaryTerm[] }[] = [];
  for (const term of approved) {
    const letter = (term.term[0] ?? "#").toUpperCase();
    const last = letters[letters.length - 1];
    if (last?.letter === letter) last.terms.push(term); else letters.push({ letter, terms: [term] });
  }
  return { letters, proposed: terms.filter((term) => term.state !== "approved" && matches(term)).sort(byName) };
}

/**
 * The Glossary view of the Memory tab (V0.11.302): the workspace's terms from A to Z with a search, and, under their own heading, the
 * terms that were proposed and wait for approval. People who can edit add, change, approve and remove terms.
 */
export function GlossaryView({ accessToken, canWrite, workspaceId }: { accessToken: string; canWrite: boolean; workspaceId: string }) {
  const [terms, setTerms, query] = useServerState<GlossaryTerm[]>({ key: workspaceKeys.glossary(workspaceId), fetch: () => getSharedGlossary(accessToken, workspaceId), initial: [] });
  const [search, setSearch] = useState("");
  const [editing, setEditing] = useState<GlossaryTerm | "new" | null>(null);
  const [name, setName] = useState("");
  const [synonyms, setSynonyms] = useState("");
  const [definition, setDefinition] = useState("");
  const [busy, setBusy] = useState(false);
  const grouped = useMemo(() => groupGlossary(terms, search), [terms, search]);
  const [state, setState] = useState<"all" | "approved" | "proposed">("all");
  const shown = [...(state === "proposed" ? [] : grouped.letters.flatMap((group) => group.terms)), ...(state === "approved" ? [] : grouped.proposed)];

  function open(term: GlossaryTerm | "new") {
    setEditing(term);
    setName(term === "new" ? "" : term.term);
    setSynonyms(term === "new" ? "" : term.synonyms.join(", "));
    setDefinition(term === "new" ? "" : term.definition);
  }

  async function run(action: () => Promise<unknown>, failure: string, success?: string) {
    setBusy(true);
    try {
      await action();
      setTerms(await getSharedGlossary(accessToken, workspaceId));
      await invalidateKeys([workspaceKeys.glossary(workspaceId)]);
      if (success) showToast("success", success);
    } catch (error) {
      showToast("error", apiMessage(error, failure));
    } finally {
      setBusy(false);
    }
  }

  async function save() {
    const input = { term: name, synonyms: synonyms.split(",").map((item) => item.trim()).filter(Boolean), definition };
    const target = editing;
    await run(() => target && target !== "new" ? updateSharedGlossaryTerm(accessToken, workspaceId, target.id, input) : createSharedGlossaryTerm(accessToken, workspaceId, input), "The term could not be saved.", "Term saved.");
    setEditing(null);
  }

  return <div className="shared-memory-section">
    <div className="shared-glossary-toolbar">
      <SearchField aria-label="Search the glossary" onValueChange={setSearch} placeholder="Search the glossary" value={search} />
      <SegmentedControl aria-label="Show terms by state" onValueChange={setState} options={[{ label: "All", value: "all" as const }, { label: "Approved", value: "approved" as const }, { label: "Proposed", value: "proposed" as const }]} value={state} />
      {canWrite ? <><Button onClick={() => open("new")} type="button" variant="main">Add a term</Button><Button busy={busy} onClick={() => void run(() => suggestSharedGlossary(accessToken, workspaceId), "Terms could not be suggested.", "Suggestions added below, if there were any.")} type="button" variant="secondary">Suggest terms</Button></> : null}
    </div>
    {/* One table, A to Z with the proposed terms after, filtered by state like decisions (V0.11.369). */}
    {shown.length ? <DataTable
      actions={(term) => canWrite ? [
        ...(term.state === "approved" ? [] : [{ icon: <Check size={14} />, label: "Approve", onSelect: () => void run(() => approveSharedGlossaryTerm(accessToken, workspaceId, term.id), "The term could not be approved.", "Term approved.") }]),
        { icon: <Pencil size={14} />, label: "Edit", onSelect: () => open(term) },
        { destructive: true, icon: <Trash size={14} />, label: term.state === "approved" ? "Delete" : "Dismiss", onSelect: () => void run(() => deleteSharedGlossaryTerm(accessToken, workspaceId, term.id), "The term could not be removed.") },
      ] : null}
      actionsLabel={(term) => `Actions for ${term.term}`}
      columns={[
        { compare: (left, right) => left.term.localeCompare(right.term), header: "Term", key: "term", render: (term) => canWrite ? <button className="rm-map-link" onClick={() => open(term)} type="button">{term.term}</button> : term.term, rowHeader: true },
        { header: "Also called", key: "synonyms", render: (term) => term.synonyms.join(", ") },
        { header: "Definition", key: "definition", render: (term) => term.definition || <span className="shared-muted-copy">No definition yet.</span> },
        { compare: (left, right) => left.state.localeCompare(right.state), header: "State", key: "state", render: (term) => <Badge tone={term.state === "approved" ? "success" : "warning"}>{term.state === "approved" ? "Approved" : "Proposed"}</Badge> },
      ]}
      empty={{ title: "No term to show" }}
      pageKey={`${search}:${state}`}
      rowKey={(term) => term.id}
      rows={shown}
    /> : query.isLoading ? null : <EmptyState action={terms.length ? <Button onClick={() => { setSearch(""); setState("all"); }} type="button" variant="secondary">Clear filters</Button> : canWrite ? <Button onClick={() => open("new")} type="button" variant="main">Add a term</Button> : undefined} description={terms.length ? "No term matches the search and state." : "Add the names and terms your team uses, or ask for suggestions from the brief and the memory cards."} title={terms.length ? "No term to show" : "No glossary yet"} />}
    {grouped.proposed.length && state !== "approved" ? <p className="shared-muted-copy">Proposed terms were found in the brief and the memory cards. Nothing proposed is used until it is approved.</p> : null}
    <Dialog
      footer={<><DialogCancel onClick={() => setEditing(null)} /><Button busy={busy} disabled={!name.trim()} type="submit" variant="main">Save term</Button></>}
      onClose={() => setEditing(null)}
      onSubmit={() => void save()}
      open={editing !== null}
      title={editing === "new" ? "Add a term" : "Edit the term"}
    >
      <Field label="Term" required><Input maxLength={SHORT_NAME_CHARS} onChange={(event) => setName(event.target.value)} value={name} /></Field>
      <Field hint="Separated by commas" label="Other names"><Input onChange={(event) => setSynonyms(event.target.value)} value={synonyms} /></Field>
      <Field label="Definition"><Textarea maxLength={GLOSSARY_DEFINITION_CHARS} onChange={(event) => setDefinition(event.target.value)} value={definition} /></Field>
    </Dialog>
  </div>;
}
