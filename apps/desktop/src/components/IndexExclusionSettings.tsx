import { useEffect, useState, type FormEvent } from "react";
import { EyeSlashIcon as EyeSlash } from "@phosphor-icons/react";
import { getIndexExclusions, saveIndexExclusions } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { Field } from "./ui/field";
import { PanelHeading } from "./ui/panel-heading";
import { Textarea } from "./ui/textarea";
import { showToast } from "./ui/toast";

/** Folders and patterns left out of the index (V0.14.141): the files stay readable and are not searched. */
export function IndexExclusionSettings({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [text, setText] = useState<string | null>(null);
  const [isSaving, setIsSaving] = useState(false);

  useEffect(() => {
    let active = true;
    getIndexExclusions(accessToken, workspaceId)
      .then((view) => { if (active) setText(view.patterns.join("\n")); })
      .catch((error) => { if (active) showToast("error", apiMessage(error, "The exclusions could not be loaded.")); });
    return () => { active = false; };
  }, [accessToken, workspaceId]);

  async function save(event: FormEvent) {
    event.preventDefault();
    setIsSaving(true);
    try {
      const view = await saveIndexExclusions(accessToken, workspaceId, (text ?? "").split("\n"));
      setText(view.patterns.join("\n"));
      showToast("success", view.changed ? `Saved. ${view.changed} ${view.changed === 1 ? "file is" : "files are"} being indexed again.` : "Saved. No file changed.");
    } catch (error) {
      showToast("error", apiMessage(error, "The exclusions could not be saved."));
    } finally { setIsSaving(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="Files left out of search and answers stay readable" icon={EyeSlash} title="Index exclusions" />
      <form onSubmit={(event) => void save(event)}>
        <Field label="One folder or pattern per line, such as drafts/ or **/*.log">{(control) => <Textarea disabled={text === null} id={control.id} onChange={(event) => setText(event.target.value)} rows={5} value={text ?? ""} />}</Field>
        <Button busy={isSaving} disabled={text === null} type="submit" variant="main">Save</Button>
      </form>
    </section>
  );
}
