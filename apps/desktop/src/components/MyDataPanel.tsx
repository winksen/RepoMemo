import { DownloadSimple as Download } from "@phosphor-icons/react";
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
    <p className="shared-muted-copy">One file with your account details, your signed-in devices, your API tokens by name (never the secret), the tasks you made or hold, your comments, your chats with CAIRN (the newest 5,000 exchanges) and what it remembers about you. It holds nothing of other people's, and no files: a workspace's owner can export the workspace with its files. The size is shown once it is saved.</p>
    <div><Button busy={busy} onClick={() => void download()} type="button" variant="secondary"><Download size={ICON_SIZE.md} /> Download my data</Button></div>
  </section>;
}
