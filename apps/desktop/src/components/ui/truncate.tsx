import { cn } from "../../lib/utils";
import { Tooltip } from "./tooltip";

/**
 * A name that may be too long for its row (a file, a path, an address): one line, cut with an
 * ellipsis, and the full text in a tooltip. Its parent must let it shrink (`min-width: 0`).
 */
export function Truncate({ as: Tag = "span", className, text }: { as?: "span" | "strong"; className?: string; text: string }) {
  return <Tooltip content={text}><Tag className={cn("rm-truncate", className)}>{text}</Tag></Tooltip>;
}
