import { DownloadSimpleIcon as Download } from "@phosphor-icons/react";
import { useState } from "react";
import { saveBlob } from "../lib/saveBlob";
import { downloadMyData } from "../lib/sharedApi";
import { apiMessage, formatBytes } from "../web/format";
import { Button } from "./ui/button";
import { ICON_SIZE } from "./ui/icon";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

/** Profile › Your data (V0.11.464): everything the server holds about the person, as one file they keep. No administrator is asked. */
export function MyDataPanel({ accessToken }: { accessToken: string }) {
  const [busy, setBusy] = useState(false);

  async function download() {
    setBusy(true);
    try {
      const { blob, filename } = await downloadMyData(accessToken);
      if (await saveBlob(blob, filename)) showToast("success", `Saved ${filename} (${formatBytes(blob.size)}).`);
    } catch (error) { showToast("error", apiMessage(error, "Your data could not be downloaded.")); } finally { setBusy(false); }
  }

  return <section className="shared-profile-panel"><PanelHeading icon={Download} title="Download my data" />
    <p className="shared-muted-copy">One file with what the server holds about you: account, tasks, comments and CAIRN chats. No files.</p>
    <div><Button busy={busy} onClick={() => void download()} type="button" variant="secondary"><Download size={ICON_SIZE.md} /> Download my data</Button></div>
  </section>;
}
