import { PanelHeading } from "./ui/panel-heading";
import { useEffect, useState } from "react";
import { LockKeyIcon as ShieldLock } from "@phosphor-icons/react";
import { getSharedAiPolicy, saveSharedAiPolicy } from "../lib/sharedApi";
import type { AiMinRole, AiPolicy } from "../types";
import { Dropdown } from "./ui/dropdown";
import { Field } from "./ui/field";
import { Toast } from "./ui/toast";
import { apiMessage } from "../web/format";
import { DigestSetting } from "./DigestSetting";
import { UpkeepSetting } from "./UpkeepSetting";
import { LearnMore } from "./ui/learn-more";

const OPTIONS: { label: string; value: AiMinRole }[] = [
  { label: "Everyone in the workspace", value: "viewer" },
  { label: "Members, administrators and owners", value: "member" },
  { label: "Administrators and owners", value: "admin" },
];

/** Which roles may trigger AI features in a workspace. Shown to owners and administrators. */
export function AiPolicySettings({ accessToken, onSaved, workspaceId }: {
  accessToken: string;
  /** Called after the policy changed, so capabilities can be reloaded. */
  onSaved?: (policy: AiPolicy) => void;
  workspaceId: string;
}) {
  const [policy, setPolicy] = useState<AiPolicy | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setPolicy(null);
    getSharedAiPolicy(accessToken, workspaceId)
      .then((next) => { if (active) setPolicy(next); })
      .catch((requestError) => { if (active) setError(apiMessage(requestError, "The AI policy could not be loaded.")); });
    return () => { active = false; };
  }, [accessToken, workspaceId]);

  async function change(value: string) {
    setIsSaving(true); setError(null); setNotice(null);
    try {
      const saved = await saveSharedAiPolicy(accessToken, workspaceId, value as AiMinRole);
      setPolicy(saved);
      setNotice("AI access updated.");
      onSaved?.(saved);
    } catch (requestError) {
      setError(apiMessage(requestError, "The AI policy could not be saved."));
    } finally { setIsSaving(false); }
  }

  const quota = policy ? (policy.requests_per_hour > 0 ? `${policy.requests_per_hour} AI requests per person per hour` : "no hourly limit") : "loading";
  return (
    <section className="shared-settings-group">
      <PanelHeading description={quota} icon={ShieldLock} title="Who can use AI" />
      <p className="shared-muted-copy">Choose which roles may start AI actions, which send cited excerpts to the text provider. <LearnMore topic="who-may-start-ai-actions" /></p>
      <div className="shared-ai-provider-form">
        <Field label="AI features available to">{(control) => <Dropdown disabled={!policy || isSaving} id={control.id} onValueChange={(value) => void change(value)} options={OPTIONS} value={policy?.min_role} />}</Field>
        <Toast kind="error" message={error} />
        <Toast kind="success" message={notice} />
      </div>
      <UpkeepSetting accessToken={accessToken} workspaceId={workspaceId} />
      <DigestSetting accessToken={accessToken} workspaceId={workspaceId} />
    </section>
  );
}
