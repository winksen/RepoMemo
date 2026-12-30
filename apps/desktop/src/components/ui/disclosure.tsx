import { CaretRightIcon as IconCaret } from "@phosphor-icons/react";
import { useId, useState, type ReactNode } from "react";
import { readAccount, writeAccount } from "../../lib/accountStorage";
import { Collapse } from "./collapse";
import { ICON_SIZE } from "./icon";

/**
 * A part of a form or page closed by default (*Advanced*, *More options*). Opening it is kept for the
 * signed-in person under `id`, so it is still open after a reload.
 */
export function Disclosure({ children, id, title }: { children: ReactNode; /** Unique per place, such as `mail.security`. */ id: string; title: string }) {
  const name = `disclosure.${id}`;
  const [open, setOpen] = useState(() => readAccount(name) === "open");
  const bodyId = useId();
  const toggle = () => {
    setOpen(!open);
    writeAccount(name, open ? null : "open");
  };
  return <div className="rm-disclosure" data-open={open ? "true" : "false"}>
    <button aria-controls={bodyId} aria-expanded={open} className="rm-disclosure-toggle" onClick={toggle} type="button"><IconCaret aria-hidden="true" size={ICON_SIZE.sm} />{title}</button>
    <div id={bodyId}><Collapse open={open}><div className="rm-disclosure-body">{children}</div></Collapse></div>
  </div>;
}
