// The ledger's two ways to bring in what is already on the server's disk or on a host: a folder, read where it
// is, and a git repository (V0.15.63).

import { useMemo, useState } from "react";
import { Button } from "../../components/ui/button";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { showToast } from "../../components/ui/toast";
import { checkSharedFolder, checkSharedRepository, connectSharedFolder, connectSharedRepository } from "../../lib/sharedApi";
import { formatNumber } from "../../lib/locale";
import type { RepoAccessCheck, RepoSource } from "../../types";
import { apiMessage } from "../format";
import { RepositoryCheckResult, RepositoryFields } from "../repositories/LinkForm";
import { EMPTY_FORM, formSettings, formToken, formWithOffer, repoOffer, type RepoForm } from "../repositories/shared";
import { useTemplate } from "./data";

interface LinkDialogProps {
  accessToken: string;
  onClose: () => void;
  /** Linked, with the first sync's job when one started. */
  onLinked: (repository: RepoSource, jobId: string | undefined) => void;
  open: boolean;
  workspaceId: string;
}

/** Resets a dialog's fields, while rendering, each time it opens or opens on another link (`null` while it is closed). */
function useStartOver(link: string | null, reset: () => void) {
  const [startedFrom, setStartedFrom] = useState<string | null>(null);
  if (link === startedFrom) return;
  setStartedFrom(link);
  if (link !== null) reset();
}

/** A folder is checked first: a git checkout is offered as a repository instead, and so are those inside it. */
export function LinkFolderDialog({ accessToken, onClose, onLinked, onLinkRepository, open, workspaceId }: LinkDialogProps & { onLinkRepository: (link: string) => void }) {
  const [link, setLink] = useState("");
  const [name, setName] = useState("");
  const [check, setCheck] = useState<RepoAccessCheck | null>(null);
  // The path the check was made for; another path asks for a new check.
  const [checkedFor, setCheckedFor] = useState("");
  const [busy, setBusy] = useState(false);
  useStartOver(open ? "" : null, () => { setLink(""); setName(""); setCheck(null); });
  const current = check && checkedFor === link.trim() ? check : null;

  async function submit() {
    if (!link.trim() || busy || current?.is_git || current?.already_connected) return;
    setBusy(true);
    try {
      if (!current) {
        setCheck(await checkSharedFolder(accessToken, workspaceId, link.trim()));
        setCheckedFor(link.trim());
      } else {
        const { repository, job } = await connectSharedFolder(accessToken, workspaceId, { link: link.trim(), name: name.trim() || undefined });
        onLinked(repository, job?.id);
      }
    } catch (error) {
      showToast("error", apiMessage(error, current ? "The folder could not be linked." : "The folder could not be checked."));
    } finally {
      setBusy(false);
    }
  }

  const primary = current?.is_git
    ? <Button onClick={() => onLinkRepository(current.root_path)} type="button" variant="main">Link as repository</Button>
    : <Button busy={busy} disabled={busy || !link.trim() || Boolean(current?.already_connected)} type="submit" variant="main">{current ? "Link folder" : "Check folder"}</Button>;

  return <Dialog description="The folder is read where it is. Nothing in it is ever changed." footer={<><DialogCancel onClick={onClose} />{primary}</>} onClose={onClose} onSubmit={() => void submit()} open={open} size="lg" title="Link folder">
    <Field hint="A folder on the server's disk." label="Folder" required>
      <Input onChange={(event) => setLink(event.target.value)} placeholder="C:\Documents\contracts or /srv/shared/contracts" value={link} />
    </Field>
    <Field label="Name" optional>
      <Input onChange={(event) => setName(event.target.value)} placeholder="The folder name" value={name} />
    </Field>
    {current?.is_git ? <div className="rm-repo-check is-warning" role="alert">
      <strong>This folder is in a git repository</strong>
      <span><code className="rm-repo-path">{current.root_path}</code> is linked as a repository instead: its committed files are indexed and kept in step with each commit.</span>
    </div> : current ? <div className="rm-repo-check">
      <strong>{formatNumber(current.indexable_files)} of {formatNumber(current.tracked_files)} files will be read</strong>
      {current.already_connected ? <span className="rm-map-muted">This folder is already linked to the workspace.</span> : null}
      {current.git_roots.length ? <>
        <span>The git repositories inside it are left out. Link each one as a repository:</span>
        <ul className="rm-repo-links">
          {current.git_roots.map((path) => <li key={path}>
            <code className="rm-repo-path">{path}</code>
            <Button aria-label={`Link ${path} as repository`} onClick={() => onLinkRepository(`${current.root_path}/${path}`)} type="button" variant="secondary">Link as repository</Button>
          </li>)}
        </ul>
      </> : null}
    </div> : null}
  </Dialog>;
}

/** The link form of Settings › Repositories, in a dialog: checked first, then linked and synced. */
export function LinkRepositoryDialog({ accessToken, initialLink, onClose, onLinked, open, workspaceId }: LinkDialogProps & { initialLink: string }) {
  const [template] = useTemplate(accessToken, workspaceId);
  const offer = useMemo(() => repoOffer(template), [template]);
  const [form, setForm] = useState<RepoForm>(EMPTY_FORM);
  const [check, setCheck] = useState<RepoAccessCheck | null>(null);
  const [checkedFor, setCheckedFor] = useState("");
  const [busy, setBusy] = useState(false);
  useStartOver(open ? initialLink : null, () => { setForm({ ...formWithOffer(offer), link: initialLink }); setCheck(null); });
  const formKey = JSON.stringify([form.link.trim(), formSettings(form), form.token, form.tokenUsername, form.deployKey, form.hostKey]);
  const current = check && checkedFor === formKey ? check : null;

  async function submit() {
    if (!form.link.trim() || busy || current?.already_connected) return;
    setBusy(true);
    try {
      const input = { link: form.link.trim(), ...formToken(form), ...formSettings(form) };
      if (!current) {
        setCheck(await checkSharedRepository(accessToken, workspaceId, input));
        setCheckedFor(formKey);
      } else {
        const { repository, job } = await connectSharedRepository(accessToken, workspaceId, { ...input, name: form.name.trim() || undefined });
        onLinked(repository, job?.id);
      }
    } catch (error) {
      showToast("error", apiMessage(error, current ? "The repository could not be linked." : "The repository link could not be checked."));
    } finally {
      setBusy(false);
    }
  }

  const stillOffered = offer.templateName !== null && form.include === offer.include && form.exclude === offer.exclude;
  return <Dialog footer={<><DialogCancel onClick={onClose} /><Button busy={busy} disabled={busy || !form.link.trim() || Boolean(current?.already_connected)} type="submit" variant="main">{current ? "Link and sync" : "Check access"}</Button></>} onClose={onClose} onSubmit={() => void submit()} open={open} size="lg" title="Link repository">
    <div className="rm-repo-form">
      <RepositoryFields form={form} offeredBy={stillOffered ? offer.templateName : null} onChange={setForm} showLink />
      {current ? <RepositoryCheckResult check={current} /> : null}
    </div>
  </Dialog>;
}
