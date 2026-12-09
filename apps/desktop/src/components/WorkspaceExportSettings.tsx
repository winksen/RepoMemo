import { useState } from "react";
import { DownloadSimple as Download, Export as PackageExport } from "@phosphor-icons/react";
import { downloadSharedWorkspaceArchive } from "../lib/sharedApi";
import { saveBlob } from "../lib/saveBlob";
import { Button } from "./ui/button";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";
import { ICON_SIZE } from "./ui/icon";
import { apiMessage } from "../web/format";
import { LearnMore } from "./ui/learn-more";

/** Downloads the workspace as one archive file. Shown to owners and administrators. */
export function WorkspaceExportSettings({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [isExporting, setIsExporting] = useState(false);

  async function exportWorkspace() {
    setIsExporting(true);
    try {
      const { blob, filename } = await downloadSharedWorkspaceArchive(accessToken, workspaceId);
      if (await saveBlob(blob, filename)) showToast("success", "The workspace archive was downloaded.");
    } catch (error) {
      showToast("error", apiMessage(error, "The workspace could not be exported."));
    } finally { setIsExporting(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="owners and administrators" icon={PackageExport} title="Export this workspace" />
      <p className="shared-muted-copy">One archive of the evidence, files, memory, tasks and history. Secrets and accounts are not included. <LearnMore topic="what-a-workspace-archive-holds" /></p>
      <div><Button busy={isExporting} onClick={() => void exportWorkspace()} variant="secondary"><Download size={ICON_SIZE.md} /> {isExporting ? "Preparing the archive…" : "Download archive"}</Button></div>
    </section>
  );
}
