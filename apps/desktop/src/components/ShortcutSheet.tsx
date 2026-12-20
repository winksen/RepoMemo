import { useEffect, useState } from "react";
import { listKey, onOpenShortcutSheet, opensHelp, SHORTCUTS, type Shortcut } from "../lib/shortcuts";
import { Dialog, DialogCancel } from "./ui/dialog";

/** The keyboard shortcuts, opened with `?` or from the account menu; it also answers the list keys. */
export function ShortcutSheet() {
  const [open, setOpen] = useState(false);
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.defaultPrevented) return;
      if (opensHelp(event)) { event.preventDefault(); setOpen(true); }
      else if (listKey(event)) event.preventDefault();
    }
    window.addEventListener("keydown", onKey);
    const stop = onOpenShortcutSheet(() => setOpen(true));
    return () => { window.removeEventListener("keydown", onKey); stop(); };
  }, []);
  if (!open) return null;
  const all: Shortcut[] = Object.values(SHORTCUTS);
  const areas = [...new Set(all.map((shortcut) => shortcut.area))];
  return <Dialog footer={<DialogCancel label="Close" onClick={() => setOpen(false)} />} onClose={() => setOpen(false)} open title="Keyboard shortcuts">
    {areas.map((area) => <section key={area}>
      <h3 className="rm-shortcuts-area">{area}</h3>
      <dl className="rm-shortcuts">{all.filter((shortcut) => shortcut.area === area).map((shortcut) => <div key={shortcut.label}>
        <dt>{shortcut.label}</dt>
        <dd>{shortcut.keys().map((key) => <kbd key={key}>{key}</kbd>)}</dd>
      </div>)}</dl>
    </section>)}
  </Dialog>;
}
