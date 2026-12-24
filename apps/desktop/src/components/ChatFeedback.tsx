import { useState } from "react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { addPersonalMemory } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { CairnIcon } from "./CairnIcon";
import { Button } from "./ui/button";
import { Dialog, DialogCancel } from "./ui/dialog";
import { IconButton } from "./ui/icon-button";
import { ICON_SIZE } from "./ui/icon";
import { Textarea } from "./ui/textarea";
import { showToast } from "./ui/toast";
import { PERSONAL_MEMORY_CHARS } from "../lib/limits";

const PREFIX = "Feedback on your answers: ";
/** The longest a memory entry may be, as the server holds it. */
const ENTRY_CHARS = PERSONAL_MEMORY_CHARS;

/** What the person thinks of how CAIRN is doing in the chat, asked in a dialog and kept in CAIRN's memory of them. */
export function ChatFeedback({ accessToken, iconOnly = false, onOpenChange, open: shown }: { accessToken: string; iconOnly?: boolean; /** Opened from elsewhere (a menu): only the dialog is drawn. */ onOpenChange?: (open: boolean) => void; open?: boolean }) {
  const [ownOpen, setOwnOpen] = useState(false);
  const controlled = shown !== undefined;
  const open = controlled ? shown : ownOpen;
  const setOpen = (next: boolean) => { if (controlled) onOpenChange?.(next); else setOwnOpen(next); };
  const [text, setText] = useState("");
  const [saving, setSaving] = useState(false);
  const room = ENTRY_CHARS - PREFIX.length;

  async function save() {
    const said = text.trim();
    if (said.length < 3 || saving) return;
    setSaving(true);
    try {
      await addPersonalMemory(accessToken, PREFIX + said);
      showToast("success", `${ASSISTANT_NAME} will bear that in mind. You can edit what it remembers in your profile.`);
      setText("");
      setOpen(false);
    } catch (error) {
      showToast("error", apiMessage(error, "Your feedback could not be saved."));
    } finally {
      setSaving(false);
    }
  }

  return <>
    {controlled ? null : iconOnly
      ? <IconButton label={`Give ${ASSISTANT_NAME} feedback`} onClick={() => setOpen(true)} size="sm" type="button"><CairnIcon size={ICON_SIZE.md} weight="fill" /></IconButton>
      : <Button onClick={() => setOpen(true)} type="button" variant="secondary"><CairnIcon size={ICON_SIZE.md} weight="fill" /> Feedback</Button>}
    <Dialog
      description="Your note is kept in what it remembers about you, and read into your later requests."
      footer={<><DialogCancel onClick={() => setOpen(false)} /><Button busy={saving} disabled={text.trim().length < 3} type="submit" variant="main">Save feedback</Button></>}
      onClose={() => setOpen(false)}
      onSubmit={() => void save()}
      open={open}
      title={`How is ${ASSISTANT_NAME} doing?`}
    >
      <div className="shared-cairn-feedback">
        <CairnIcon size={56} weight="fill" />
        <Textarea aria-label={`Feedback for ${ASSISTANT_NAME}`} maxLength={room} onChange={(event) => setText(event.target.value)} placeholder="What should it keep doing, or do differently?" rows={4} value={text} />
        <small>{text.length} / {room}</small>
      </div>
    </Dialog>
  </>;
}
