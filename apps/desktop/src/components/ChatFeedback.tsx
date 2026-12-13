import { useState } from "react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { addPersonalMemory } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { showToast } from "./ui/toast";

const PREFIX = "Feedback on your answers: ";
/** The longest a memory entry may be, as the server holds it. */
const ENTRY_CHARS = 280;

/** Above the message box: what the person thinks of how CAIRN is doing in the chat, kept in CAIRN's memory of them. */
export function ChatFeedback({ accessToken }: { accessToken: string }) {
  const [open, setOpen] = useState(false);
  const [text, setText] = useState("");
  const [saving, setSaving] = useState(false);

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

  if (!open) return <Button className="shared-cairn-feedback-ask" onClick={() => setOpen(true)} type="button" variant="secondary">How is {ASSISTANT_NAME} doing?</Button>;
  // Not a form of its own: it sits inside the message form, so Enter is handled here and must not send the message.
  return <div className="shared-cairn-feedback">
    <input aria-label={`How is ${ASSISTANT_NAME} doing?`} autoFocus className="rm-input" maxLength={ENTRY_CHARS - PREFIX.length} onChange={(event) => setText(event.target.value)} onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); void save(); } if (event.key === "Escape") { event.stopPropagation(); setOpen(false); } }} placeholder="What should it keep doing, or do differently?" value={text} />
    <Button busy={saving} disabled={text.trim().length < 3} onClick={() => void save()} type="button" variant="main">Save feedback</Button>
    <Button onClick={() => setOpen(false)} type="button" variant="secondary">Cancel</Button>
  </div>;
}
