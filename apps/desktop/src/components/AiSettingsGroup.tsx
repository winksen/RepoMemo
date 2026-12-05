import type { ReactNode } from "react";
import { Sparkle } from "@phosphor-icons/react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { PanelHeading } from "./ui/panel-heading";

/**
 * Everything a workspace sets about AI, in one panel drawn like Customization: its models and abilities, who may use AI and
 * what it has used. The parts keep their own loading and saving; the panel's styles draw their headings as part titles.
 */
export function AiSettingsGroup({ children }: { children: ReactNode }) {
  return (
    <section className="shared-settings-panel shared-ai-settings">
      <PanelHeading icon={Sparkle} iconSize={28} iconWeight="fill" title={`AI and ${ASSISTANT_NAME}`} />
      <p className="shared-muted-copy">Choose the models this workspace uses, what {ASSISTANT_NAME} may do, who may use AI and how much.</p>
      {children}
    </section>
  );
}
