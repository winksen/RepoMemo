import { Globe } from "@phosphor-icons/react";
import { useEffect, useState } from "react";
import { Button } from "../../components/ui/button";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { getSharedPublicPreview, listSharedPublications, previewSharedPublication, publishSharedArtifact, republishSharedPublication, withdrawSharedPublication, type PublicPreview, type PublicationPreview, type PublicationView } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import { apiMessage, formatTime } from "../format";

/** A publication's state in words, with what to do about it. */
export function publicationWords(publication: Pick<PublicationView, "status" | "original" | "version">): string {
  const state = publication.status === "published" ? "Live" : publication.status === "withdrawn" ? "Withdrawn: the page is down" : "Stale: its source lost access, so it is not served until you publish again";
  const original = publication.original === "original_changed" ? " The original has changed since: republish to update the page." : publication.original === "source_removed" ? " The original was removed." : "";
  return `${state}. Version ${publication.version}.${original}`;
}

/** The address of a public page, on the server that serves it. */
export function publicAddress(slug: string): string {
  return `${window.location.origin}/public/p/${encodeURIComponent(slug)}`;
}

/**
 * The review step of publishing a file (V0.11.28): it shows exactly the text that would become public and what was taken out (images, raw
 * HTML, e-mail addresses, every link that is not a plain https address). Publishing sends back the preview's token, so what was reviewed is
 * what is published; if the file changed since, the server refuses and the preview is made again.
 */
export function PublishDialog({ accessToken, artifactId, onClose, onDone, republishId }: { accessToken: string; artifactId: string; onClose: () => void; onDone: () => void; republishId?: string }) {
  const [preview, setPreview] = useState<PublicationPreview | null>(null);
  const [title, setTitle] = useState("");
  const [busy, setBusy] = useState(false);

  async function load() {
    setBusy(true);
    try {
      const made = await previewSharedPublication(accessToken, artifactId);
      setPreview(made); setTitle(made.title);
    } catch (error) { showToast("error", apiMessage(error, "The preview could not be made.")); onClose(); } finally { setBusy(false); }
  }
  useEffect(() => { void load(); // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function publish() {
    if (!preview) return;
    setBusy(true);
    try {
      if (republishId) await republishSharedPublication(accessToken, republishId, { reviewToken: preview.review_token, title: title.trim() });
      else await publishSharedArtifact(accessToken, artifactId, { reviewToken: preview.review_token, title: title.trim() });
      showToast("success", republishId ? "The page was updated." : "Published. The page is public now.");
      onDone();
      onClose();
    } catch (error) {
      showToast("error", apiMessage(error, "It could not be published."));
      void load();
    } finally { setBusy(false); }
  }

  return (
    <Dialog
      description="This is exactly the text that becomes public, as a copy: changing or deleting the original later changes nothing public. Comments, citations, people and file paths are never part of it."
      footer={<><DialogCancel onClick={onClose} /><Button busy={busy} disabled={!preview || !title.trim()} type="submit" variant="main">{republishId ? "Publish again" : "Publish"}</Button></>}
      onClose={onClose}
      onSubmit={() => void publish()}
      open
      size="lg"
      title={republishId ? "Publish again" : "Publish a snapshot"}
    >
      {preview ? <>
        <Field label="Title" required><Input maxLength={120} onChange={(event) => setTitle(event.target.value)} value={title} /></Field>
        {preview.removed.length ? <div><strong>Taken out</strong><ul>{preview.removed.map((item) => <li key={item}>{item}</li>)}</ul></div> : <p className="shared-muted-copy">Nothing was taken out.</p>}
        <strong>The public text</strong>
        <pre className="shared-publication-text">{preview.body_markdown}</pre>
      </> : <p className="shared-muted-copy">Making the preview…</p>}
    </Dialog>
  );
}

/**
 * The publications of a workspace (V0.11.28), for administrators: each page with its state, a preview of exactly what a reader is served now,
 * *Publish again* (after a fresh review) and *Withdraw*, which takes the page down. Publishing itself starts from a file's page.
 */
export function PublicationsPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const confirm = useConfirm();
  const key = workspaceKeys.publications(workspaceId);
  const [publications] = useServerState<PublicationView[]>({ key, fetch: () => listSharedPublications(accessToken, workspaceId), initial: [] });
  const [shown, setShown] = useState<{ id: string; preview: PublicPreview } | null>(null);
  const [republishing, setRepublishing] = useState<PublicationView | null>(null);
  const [busy, setBusy] = useState(false);

  async function look(id: string) {
    try { setShown({ id, preview: await getSharedPublicPreview(accessToken, id) }); } catch (error) { showToast("error", apiMessage(error, "The preview could not be read.")); }
  }
  async function withdraw(publication: PublicationView) {
    if (!(await confirm({ action: "Withdraw", danger: true, description: "The page is taken down. A shared cache may keep it for up to a minute.", title: `Withdraw “${publication.title}”?` }))) return;
    setBusy(true);
    try { await withdrawSharedPublication(accessToken, publication.id); await invalidateKeys([key]); showToast("success", "Withdrawn: the page is down."); } catch (error) { showToast("error", apiMessage(error, "It could not be withdrawn.")); } finally { setBusy(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="administrators" icon={Globe} title="Public pages" />
      <p className="shared-muted-copy">Publish a snapshot of a text or Markdown file from the file's own page. Anyone can read a published page, with no account. It needs the operator to turn publishing on.</p>
      {publications.length ? <ul>{publications.map((publication) => (
        <li key={publication.id}>
          <strong>{publication.title}</strong> <span className="shared-muted-copy">{publicationWords(publication)} Published {formatTime(publication.published_at)}.</span>
          {publication.status === "published" ? <> <a href={publicAddress(publication.slug)} rel="noreferrer" target="_blank">Open the public page</a></> : null}
          <Button disabled={busy} onClick={() => void look(publication.id)} type="button" variant="secondary">What readers get</Button>
          {publication.source_artifact_id && publication.original !== "source_removed" ? <Button disabled={busy} onClick={() => setRepublishing(publication)} type="button" variant="secondary">Publish again</Button> : null}
          {publication.status === "published" ? <Button disabled={busy} onClick={() => void withdraw(publication)} type="button" variant="secondary">Withdraw</Button> : null}
        </li>
      ))}</ul> : <p className="shared-muted-copy">Nothing is published.</p>}
      {shown ? <Dialog footer={<Button onClick={() => setShown(null)} type="button" variant="main">Close</Button>} onClose={() => setShown(null)} open size="lg" title={shown.preview.served ? "What a reader is served now" : "Nothing is served"}>
        {shown.preview.served ? <><p><strong>{shown.preview.title}</strong> (version {shown.preview.version}; a shared cache keeps it at most {shown.preview.cache_seconds} seconds)</p><pre className="shared-publication-text">{shown.preview.body_markdown}</pre></> : <p>This page is {shown.preview.status}: a reader gets a plain “not found”.</p>}
      </Dialog> : null}
      {republishing?.source_artifact_id ? <PublishDialog accessToken={accessToken} artifactId={republishing.source_artifact_id} onClose={() => setRepublishing(null)} onDone={() => void invalidateKeys([key])} republishId={republishing.id} /> : null}
    </section>
  );
}

/** On a file's page, for administrators: the start of publishing it as a public snapshot, through the review step. */
export function PublishFileButton({ accessToken, artifactId, workspaceId }: { accessToken: string; artifactId: string; workspaceId: string }) {
  const [open, setOpen] = useState(false);
  return (
    <section className="shared-record-panel">
      <h2>Public page</h2>
      <p className="shared-muted-copy">Publish a snapshot of this text or Markdown file for anyone to read, after reviewing exactly what would be public.</p>
      <Button onClick={() => setOpen(true)} type="button" variant="secondary">Publish a snapshot…</Button>
      {open ? <PublishDialog accessToken={accessToken} artifactId={artifactId} onClose={() => setOpen(false)} onDone={() => void invalidateKeys([workspaceKeys.publications(workspaceId)])} /> : null}
    </section>
  );
}
