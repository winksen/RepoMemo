import * as PopoverPrimitive from "@radix-ui/react-popover";
import { useEffect, useState } from "react";
import { CircleIcon as Circle, CheckCircleIcon as CircleCheck, ListChecksIcon as ListCheck } from "@phosphor-icons/react";
import { getSharedOnboarding, setSharedOnboardingDismissed } from "../lib/sharedApi";
import type { WorkspaceOnboarding } from "../types";
import { useLiveRefresh } from "../lib/liveEvents";
import { Button } from "./ui/button";
import { showToast } from "./ui/toast";
import { ICON_SIZE } from "./ui/icon";
import { apiMessage } from "../web/format";
import { t } from "../lib/messages";
import { TrySampleWorkspaceButton } from "./SampleWorkspace";

/** Activity that can complete a step. */
const CHECKLIST_ACTIONS = /^(artifact_|evidence_|memory_|repository_|member_|invitation_)/;

/**
 * The first-value checklist (V0.6.1): add evidence, make it searchable, save a cited memory, bring in a teammate. A step is
 * done because the thing exists in the workspace, never because it was clicked, and none needs an AI provider. It is a button
 * with its progress that opens the steps in a menu (V0.11.83), so it stays out of the page. Once every step is done a person can
 * hide it for themselves; until then it stays, since it is only a button.
 */
export function OnboardingChecklist({ accessToken, workspaceId, sampleOrganizationId }: { accessToken: string; workspaceId: string; /** Where a sample workspace would be made; left out where none is offered. */ sampleOrganizationId?: string }) {
  const [onboarding, setOnboarding] = useState<WorkspaceOnboarding | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [open, setOpen] = useState(false);

  async function load() {
    try {
      setOnboarding(await getSharedOnboarding(accessToken, workspaceId));
    } catch (error) {
      showToast("error", apiMessage(error, t("onboarding.readFailed")));
    }
  }

  useEffect(() => { setOnboarding(null); void load(); }, [accessToken, workspaceId]);
  useLiveRefresh(() => void load(), CHECKLIST_ACTIONS);

  async function hide() {
    setIsSaving(true);
    try {
      await setSharedOnboardingDismissed(accessToken, workspaceId, true);
      setOpen(false);
      setOnboarding((current) => (current ? { ...current, dismissed: true } : current));
    } catch (error) {
      showToast("error", apiMessage(error, t("onboarding.saveFailed")));
    } finally {
      setIsSaving(false);
    }
  }

  if (!onboarding) return null;
  const complete = onboarding.done_count === onboarding.total_count;
  // A dismissed checklist stays gone, done or not (V0.11.398).
  if (onboarding.dismissed) return null;
  const halfway = onboarding.done_count * 2 >= onboarding.total_count;
  return (
    <PopoverPrimitive.Root onOpenChange={setOpen} open={open}>
      <PopoverPrimitive.Trigger asChild>
        <Button type="button" variant="secondary"><ListCheck size={ICON_SIZE.md} /> {t("onboarding.button", { done: onboarding.done_count, total: onboarding.total_count })}{halfway ? <progress aria-hidden="true" className="rm-checklist-progress" max={onboarding.total_count} value={onboarding.done_count} /> : null}</Button>
      </PopoverPrimitive.Trigger>
      <PopoverPrimitive.Portal>
        <PopoverPrimitive.Content align="end" aria-labelledby="onboarding-heading" className="rm-checklist-popover" collisionPadding={12} sideOffset={8}>
          <div className="rm-checklist-head"><strong id="onboarding-heading">{t("onboarding.title", { template: onboarding.template_name })}</strong><span>{t("onboarding.progress", { done: onboarding.done_count, total: onboarding.total_count })}</span></div>
          <ol className="rm-checklist-steps">
            {onboarding.steps.map((step) => (
              <li data-done={step.done} key={step.id}>
                {step.done ? <CircleCheck aria-hidden size={ICON_SIZE.md} /> : <Circle aria-hidden size={ICON_SIZE.md} />}
                <div><strong>{step.title}</strong><span className="shared-muted-copy">{step.detail}</span></div>
                <span className="rm-checklist-state">{step.done ? t("onboarding.stepDone") : t("onboarding.stepTodo")}</span>
              </li>
            ))}
          </ol>
          <Button disabled={isSaving} onClick={() => void hide()} type="button" variant="secondary">{t(complete ? "onboarding.hideComplete" : "onboarding.hide")}</Button>
          {sampleOrganizationId && !complete ? <TrySampleWorkspaceButton accessToken={accessToken} organizationId={sampleOrganizationId} /> : null}
        </PopoverPrimitive.Content>
      </PopoverPrimitive.Portal>
    </PopoverPrimitive.Root>
  );
}
