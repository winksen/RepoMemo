import { type ChangeEvent, type FormEvent, useEffect, useState } from "react";
import { IdentificationCardIcon as IdentificationCard } from "@phosphor-icons/react";
import { type Instance, fetchInstance, saveInstance } from "../lib/sharedApi";
import { useUnsavedChanges } from "../lib/unsavedChanges";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { Field } from "./ui/field";
import { Input } from "./ui/input";
import { PanelHeading } from "./ui/panel-heading";
import { SkeletonForm } from "./ui/skeleton";
import { Textarea } from "./ui/textarea";
import { showToast } from "./ui/toast";

/** Longest side of a stored logo, in pixels. */
const LOGO_SIDE = 384;

/** Redraws the chosen picture as a small PNG, which also drops its metadata: the logo is public. */
async function logoAddress(file: File): Promise<string> {
  const picture = await createImageBitmap(file);
  const scale = Math.min(1, LOGO_SIDE / Math.max(picture.width, picture.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(picture.width * scale);
  canvas.height = Math.round(picture.height * scale);
  canvas.getContext("2d")?.drawImage(picture, 0, 0, canvas.width, canvas.height);
  picture.close();
  return canvas.toDataURL("image/png");
}

/** The logo, name and description the sign-in page shows for this installation (system administrators). */
export function InstanceSettings({ accessToken }: { accessToken: string }) {
  const [saved, setSaved] = useState<Instance | null>(null);
  const [draft, setDraft] = useState<Instance>({ name: "", description: "", logo: null });
  const [isBusy, setIsBusy] = useState(false);

  useEffect(() => {
    void fetchInstance()
      .then((instance) => { setSaved(instance); setDraft(instance); })
      .catch((error) => showToast("error", apiMessage(error, "The instance details could not be loaded.")));
  }, []);
  const changed = saved !== null && (draft.name !== saved.name || draft.description !== saved.description || draft.logo !== saved.logo);
  useUnsavedChanges(changed, { subject: "the unsaved instance details" });

  async function choose(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    try {
      const logo = await logoAddress(file);
      setDraft((current) => ({ ...current, logo }));
    } catch {
      showToast("error", "Choose a PNG, JPEG or WebP image.");
    }
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    setIsBusy(true);
    try {
      const instance = await saveInstance(accessToken, draft);
      setSaved(instance);
      setDraft(instance);
      showToast("success", "Saved. The sign-in page shows it now.");
    } catch (error) {
      showToast("error", apiMessage(error, "The instance details could not be saved."));
    } finally {
      setIsBusy(false);
    }
  }

  if (!saved) return <SkeletonForm label="Loading the instance details" />;
  return <section className="shared-settings-group">
    <PanelHeading icon={IdentificationCard} title="Instance" />
    <p className="shared-muted-copy">Shown on the sign-in page, to anyone who can open it.</p>
    <form className="shared-setup-form rm-instance-form" onSubmit={save}>
      <Field label="Name"><Input maxLength={60} onChange={(event) => setDraft({ ...draft, name: event.target.value })} placeholder="Acme Engineering" value={draft.name} /></Field>
      <Field label="Description"><Textarea maxLength={300} onChange={(event) => setDraft({ ...draft, description: event.target.value })} placeholder="Who this is for, and where to get help." rows={3} value={draft.description} /></Field>
      <Field hint="PNG, JPEG or WebP." label="Logo"><Input accept="image/png,image/jpeg,image/webp" onChange={(event) => void choose(event)} type="file" /></Field>
      {draft.logo ? <div className="rm-instance-logo"><img alt="Chosen logo" src={draft.logo} /><Button onClick={() => setDraft({ ...draft, logo: null })} type="button" variant="secondary">Remove logo</Button></div> : null}
      <div><Button busy={isBusy} disabled={!changed} type="submit" variant="main">Save instance settings</Button></div>
    </form>
  </section>;
}
