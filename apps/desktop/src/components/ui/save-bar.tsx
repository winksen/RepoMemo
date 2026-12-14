import { useUnsavedChanges } from "../../lib/unsavedChanges";
import { Button } from "./button";

/**
 * The bar held at the foot of a long form while it has changes: how many, *Discard* and *Save
 * changes*. It also guards the page: leaving it or closing the tab with changes asks first.
 * Put it last inside the form's scrolling page; it shows nothing while there are no changes.
 */
export function SaveBar({ busy = false, changes, disabled = false, onDiscard, onSave }: {
  busy?: boolean;
  /** How many values differ from the saved ones. */
  changes: number;
  /** Save is refused (a value is out of range). */
  disabled?: boolean;
  onDiscard: () => void;
  onSave: () => void;
}) {
  const subject = `${changes} unsaved change${changes === 1 ? "" : "s"}`;
  useUnsavedChanges(changes > 0, { subject: `the ${subject}` });
  if (!changes) return null;
  return <div aria-label="Unsaved changes" className="rm-save-bar" role="region">
    <span aria-live="polite">{subject}</span>
    <div className="rm-save-bar-actions">
      <Button disabled={busy} onClick={onDiscard} variant="secondary">Discard</Button>
      <Button busy={busy} disabled={disabled} onClick={onSave} variant="main">Save changes</Button>
    </div>
  </div>;
}
