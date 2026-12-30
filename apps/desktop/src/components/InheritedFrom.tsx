import { BuildingsIcon as Buildings } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { navigate } from "../web/router";
import { ICON_SIZE } from "./ui/icon";

/**
 * Where an inherited setting comes from (V0.11.347): "From your organization: Acme · <what it set>" and a link to
 * where it is set, instead of repeating the field.
 */
export function InheritedFrom({ href, linkLabel, source, value }: { href: string; linkLabel: string; /** The organization's name. */ source: string; value?: ReactNode }) {
  return <p className="rm-inherited">
    <Buildings aria-hidden="true" size={ICON_SIZE.sm} />
    <span>From your organization: <strong>{source}</strong>{value ? <> · {value}</> : null}</span>
    <a className="rm-inherited-link" href={href} onClick={(event) => {
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) return;
      event.preventDefault();
      navigate(href);
    }}>{linkLabel}</a>
  </p>;
}
