import { useState } from "react";
import { FlaskIcon as Flask, TrashIcon as Trash } from "@phosphor-icons/react";
import { createSampleWorkspace } from "../lib/sampleWorkspace";
import { deleteSharedWorkspace } from "../lib/sharedApi";
import { openCreatedWorkspace } from "../lib/newWorkspaceBridge";
import { apiMessage } from "../web/format";
import { t } from "../lib/messages";
import { Button } from "./ui/button";
import { useConfirm } from "./ui/confirm-dialog";
import { showToast } from "./ui/toast";
import { ICON_SIZE } from "./ui/icon";

/** *Try a sample workspace* (V0.11.59), offered by the getting-started checklist. */
export function TrySampleWorkspaceButton({ accessToken, organizationId }: { accessToken: string; organizationId: string }) {
  const [isMaking, setIsMaking] = useState(false);

  async function make() {
    setIsMaking(true);
    try {
      const { workspace, missing } = await createSampleWorkspace(accessToken, organizationId);
      if (missing.length) showToast("error", t("sample.partial", { missing: missing.join(", ") }));
      else showToast("success", t("sample.made"));
      openCreatedWorkspace(workspace);
    } catch (error) {
      showToast("error", apiMessage(error, t("sample.failed")));
    } finally {
      setIsMaking(false);
    }
  }

  return <Button disabled={isMaking} onClick={() => void make()} type="button" variant="secondary"><Flask size={ICON_SIZE.md} /> {isMaking ? t("sample.making") : t("sample.try")}</Button>;
}

/** Says a workspace is a sample and deletes it in one step. */
export function SampleWorkspaceNotice({ accessToken, workspaceId, canDelete, onDeleted }: { accessToken: string; workspaceId: string; canDelete: boolean; onDeleted: (workspaceId: string) => void }) {
  const confirm = useConfirm();
  const [isDeleting, setIsDeleting] = useState(false);

  async function remove() {
    if (!(await confirm({ title: t("sample.deleteTitle"), description: t("sample.deleteDetail"), action: t("sample.delete"), danger: true }))) return;
    setIsDeleting(true);
    try {
      await deleteSharedWorkspace(accessToken, workspaceId);
      showToast("success", t("sample.deleted"));
      onDeleted(workspaceId);
    } catch (error) {
      showToast("error", apiMessage(error, t("sample.deleteFailed")));
      setIsDeleting(false);
    }
  }

  return (
    <div className="rm-sample-notice">
      <p><strong>{t("sample.label")}</strong> <span className="shared-muted-copy">{t("sample.about")}</span></p>
      {canDelete ? <Button disabled={isDeleting} onClick={() => void remove()} type="button" variant="secondary"><Trash size={ICON_SIZE.md} /> {t("sample.delete")}</Button> : null}
    </div>
  );
}
