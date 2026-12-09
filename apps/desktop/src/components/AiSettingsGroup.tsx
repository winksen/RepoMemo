import type { ReactNode } from "react";
import { Sparkle } from "@phosphor-icons/react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { SettingsPanel } from "./blocks";

/**
 * Everything a workspace sets about AI, in one panel drawn like Customization: its models and abilities, who may use AI and
 * what it has used. The parts keep their own loading and saving; the panel's styles draw their headings as part titles.
 */
export function AiSettingsGroup({ children }: { children: ReactNode }) {
  return <SettingsPanel className="shared-ai-settings" description={`Choose the models this workspace uses, what ${ASSISTANT_NAME} may do, who may use AI and how much.`} icon={Sparkle} title={`AI and ${ASSISTANT_NAME}`}>{children}</SettingsPanel>;
}
