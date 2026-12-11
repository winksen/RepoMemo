import { Check, Pencil, Trash } from "@phosphor-icons/react";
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

  const row = (term: GlossaryTerm) => <li className="shared-glossary-term" key={term.id}>
    <strong>{term.term}</strong>{term.synonyms.length ? <span className="shared-muted-copy"> · also {term.synonyms.join(", ")}</span> : null}
    <p>{term.definition || <span className="shared-muted-copy">No definition yet.</span>}</p>
    {canWrite ? <span className="shared-glossary-actions">
      {term.state === "approved" ? null : <Button aria-label={`Approve ${term.term}`} busy={busy} onClick={() => void run(() => approveSharedGlossaryTerm(accessToken, workspaceId, term.id), "The term could not be approved.", "Term approved.")} type="button" variant="secondary"><Check size={14} /> Approve</Button>}
      <Button aria-label={`Edit ${term.term}`} onClick={() => open(term)} type="button" variant="secondary"><Pencil size={14} /> Edit</Button>
      <Button aria-label={term.state === "approved" ? `Delete ${term.term}` : `Dismiss ${term.term}`} busy={busy} onClick={() => void run(() => deleteSharedGlossaryTerm(accessToken, workspaceId, term.id), "The term could not be removed.")} type="button" variant="secondary"><Trash size={14} /> {term.state === "approved" ? "Delete" : "Dismiss"}</Button>
    </span> : null}
  </li>;

  return <div className="shared-memory-section">
    <div className="shared-glossary-toolbar">
      <SearchField aria-label="Search the glossary" onValueChange={setSearch} placeholder="Search the glossary" value={search} />
      {canWrite ? <><Button onClick={() => open("new")} type="button" variant="main">Add a term</Button><Button busy={busy} onClick={() => void run(() => suggestSharedGlossary(accessToken, workspaceId), "Terms could not be suggested.", "Suggestions added below, if there were any.")} type="button" variant="secondary">Suggest terms</Button></> : null}
    </div>
    {grouped.letters.length ? grouped.letters.map(({ letter, terms: group }) => <section key={letter}><h3>{letter}</h3><ul className="shared-glossary-list">{group.map(row)}</ul></section>)
      : query.isLoading ? null : <EmptyState description={terms.length ? "No approved term matches." : "Add the names and terms your team uses, or ask for suggestions from the brief and the memory cards."} title={terms.length ? "No term to show" : "No glossary yet"} />}
    {grouped.proposed.length ? <section><h3>Proposed</h3><p className="shared-muted-copy">Found in the brief and the memory cards. Nothing here is used until it is approved.</p><ul className="shared-glossary-list">{grouped.proposed.map(row)}</ul></section> : null}
    <Dialog
      footer={<><DialogCancel onClick={() => setEditing(null)} /><Button busy={busy} disabled={!name.trim()} type="submit" variant="main">Save term</Button></>}
      onClose={() => setEditing(null)}
      onSubmit={() => void save()}
      open={editing !== null}
      title={editing === "new" ? "Add a term" : "Edit the term"}
    >
      <Field label="Term" required><Input maxLength={80} onChange={(event) => setName(event.target.value)} value={name} /></Field>
      <Field hint="Separated by commas" label="Other names"><Input onChange={(event) => setSynonyms(event.target.value)} value={synonyms} /></Field>
      <Field label="Definition"><Textarea maxLength={1000} onChange={(event) => setDefinition(event.target.value)} value={definition} /></Field>
    </Dialog>
  </div>;
}
