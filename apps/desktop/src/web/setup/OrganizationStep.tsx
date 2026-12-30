import { useState } from "react";
import type { FormEvent } from "react";
import { ArrowLeftIcon as ArrowLeft, ArrowRightIcon as ArrowRight, CheckCircleIcon as CircleCheck } from "@phosphor-icons/react";
import { createSharedOrganization, createSharedWorkspace } from "../../lib/sharedApi";
import { TemplatePicker } from "../../components/TemplatePicker";
import { useTemplateCatalogue } from "../workspace/data";
import { Button } from "../../components/ui/button";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { showToast } from "../../components/ui/toast";
import { ICON_SIZE } from "../../components/ui/icon";
import { apiMessage } from "../format";
import { StepHeading } from "./StepFrame";
import { NAME_CHARS } from "../../lib/limits";

export function OrganizationStep({ accessToken, created, onBack, onCreated, onNext }: {
  accessToken: string;
  created: { organization: string; workspace: string | null } | null;
  onBack: () => void;
  onCreated: (created: { organization: string; workspace: string | null }) => void;
  onNext: () => void;
}) {
  const [organization, setOrganization] = useState("");
  const [workspace, setWorkspace] = useState("");
  const [templateId, setTemplateId] = useState("general");
  const [templates] = useTemplateCatalogue(accessToken);
  const [isBusy, setIsBusy] = useState(false);
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsBusy(true);
    try {
      const createdOrganization = await createSharedOrganization(accessToken, organization.trim());
      const createdWorkspace = workspace.trim() ? await createSharedWorkspace(accessToken, createdOrganization.id, workspace.trim(), templates.length > 1 ? templateId : undefined) : null;
      onCreated({ organization: createdOrganization.name, workspace: createdWorkspace?.workspace.name ?? null });
      onNext();
    } catch (error) { showToast("error", apiMessage(error, "The organization could not be created.")); }
    finally { setIsBusy(false); }
  }
  return <>
    <StepHeading eyebrow="Step 6 of 7" title="Create a first workspace">
      Optional. An organization is a team or company; a workspace holds one body of knowledge, such as a project or a service. You own what you create here and can invite people afterwards.
    </StepHeading>
    {created ? <p className="rm-setup-created"><CircleCheck size={ICON_SIZE.md} /> Created {created.organization}{created.workspace ? ` with the workspace ${created.workspace}` : ""}.</p> : null}
    {created ? <div className="rm-setup-actions"><Button onClick={onBack} type="button" variant="secondary"><ArrowLeft size={ICON_SIZE.md} /> Back</Button><Button onClick={onNext} type="button" variant="main"><ArrowRight size={ICON_SIZE.md} /> Continue</Button></div> : <form className="shared-setup-form" onSubmit={submit}>
      <Field label="Organization name" required><Input maxLength={NAME_CHARS} onChange={(event) => setOrganization(event.target.value)} placeholder="Acme Engineering" value={organization} /></Field>
      <Field label="Workspace name" optional><Input maxLength={NAME_CHARS} onChange={(event) => setWorkspace(event.target.value)} placeholder="Payments service" value={workspace} /></Field>
      {workspace.trim() ? <TemplatePicker disabled={isBusy} name="setup-template" onChange={setTemplateId} templates={templates} value={templateId} /> : null}
      <div className="rm-setup-actions">
        <Button disabled={isBusy} onClick={onBack} variant="secondary"><ArrowLeft size={ICON_SIZE.md} /> Back</Button>
        <span className="rm-setup-actions-end"><Button disabled={isBusy} onClick={onNext} variant="secondary">Skip</Button><Button busy={isBusy} disabled={!organization.trim()} type="submit" variant="main">Create and continue</Button></span>
      </div>
    </form>}
  </>;
}
