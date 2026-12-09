import { ASSISTANT_NAME } from "../lib/assistantName";
import { CairnIcon } from "./CairnIcon";
import { ICON_SIZE } from "./ui/icon";

/** The one label on text that CAIRN wrote: a summary, the brief, an answer (V0.11.157). */
export function GeneratedLabel({ detail }: { detail?: string }) {
  return <small className="shared-generated-label"><CairnIcon size={ICON_SIZE.sm} /> Written by {ASSISTANT_NAME}{detail ? ` · ${detail}` : ""}</small>;
}
