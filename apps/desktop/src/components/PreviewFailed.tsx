import { downloadSharedArtifactFile } from "../lib/sharedApi";
import { saveBlob } from "../lib/saveBlob";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { showToast } from "./ui/toast";

/** Why a preview could not be made, and the original to open instead (V0.14.157). */
export function PreviewFailed({ accessToken, artifactId, filename, reason }: { accessToken: string; artifactId: string; filename: string; reason: string }) {
  async function download() {
    try { await saveBlob(await downloadSharedArtifactFile(accessToken, artifactId), filename); }
    catch (error) { showToast("error", apiMessage(error, "The file could not be downloaded.")); }
  }
  return <div className="shared-doc-note">
    <p>{reason}</p>
    <Button onClick={() => void download()} type="button" variant="secondary">Download the original</Button>
  </div>;
}
