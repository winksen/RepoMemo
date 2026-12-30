import { DownloadSimpleIcon as DownloadSimple, UploadSimpleIcon as UploadSimple } from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { Button } from "../../components/ui/button";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { ICON_SIZE } from "../../components/ui/icon";
import { Table } from "../../components/ui/table";
import { showToast } from "../../components/ui/toast";
import { saveBlob } from "../../lib/saveBlob";
import { saveSystemSettings } from "../../lib/sharedApi";
import type { SystemSetting, SystemSettings } from "../../types";
import { apiMessage } from "../format";
import { settingChanges, settingsFile, type SettingChange } from "./settingsFileText";

/** The run-time settings as a file to bring to another server, with a preview before anything changes (V0.12.199). */
export function SettingsFile({ accessToken, label, onSaved, settings }: {
  accessToken: string;
  label: (setting: SystemSetting, value: boolean | number | string) => string;
  onSaved: (settings: SystemSettings) => void;
  settings: SystemSettings;
}) {
  const input = useRef<HTMLInputElement>(null);
  const [preview, setPreview] = useState<{ changes: SettingChange[]; unknown: string[] } | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  async function save() {
    if (await saveBlob(new Blob([settingsFile(settings.settings)], { type: "application/json" }), "repomemo-settings.json")) showToast("success", "The settings are saved.");
  }

  async function read(file: File) {
    try { setPreview(settingChanges(await file.text(), settings.settings)); }
    catch { showToast("error", "This is not a file of RepoMemo settings."); }
  }

  async function apply(changes: SettingChange[]) {
    setIsBusy(true);
    try {
      onSaved(await saveSystemSettings(accessToken, Object.fromEntries(changes.map(({ setting, value }) => [setting.key, value]))));
      setPreview(null);
      showToast("success", `${changes.length} setting${changes.length === 1 ? "" : "s"} changed. They apply now.`);
    } catch (error) { showToast("error", apiMessage(error, "The settings could not be changed. Nothing was.")); }
    finally { setIsBusy(false); }
  }

  return <section className="shared-settings-group">
    <p className="shared-muted-copy">Take your settings to another server. Passwords, keys, mail and sign-in providers are not in the file.</p>
    <div className="shared-form-actions">
      <Button onClick={() => void save()} variant="secondary"><DownloadSimple size={ICON_SIZE.md} /> Save settings to a file</Button>
      <input accept="application/json,.json" aria-label="Settings file" hidden onChange={(event) => { const file = event.target.files?.[0]; event.target.value = ""; if (file) void read(file); }} ref={input} type="file" />
      <Button onClick={() => input.current?.click()} variant="secondary"><UploadSimple size={ICON_SIZE.md} /> Bring settings from a file</Button>
    </div>
    <Dialog description={preview?.changes.length ? "These settings change, and nothing else. All of them are checked before one is saved." : "Every setting in the file already has that value here."}
      footer={<><DialogCancel onClick={() => setPreview(null)} />{preview?.changes.length ? <Button busy={isBusy} onClick={() => void apply(preview.changes)} variant="main">Change {preview.changes.length} setting{preview.changes.length === 1 ? "" : "s"}</Button> : null}</>}
      onClose={() => setPreview(null)} open={preview !== null} title="Settings from the file">
      {preview?.changes.length ? <Table>
        <thead><tr><th scope="col">Setting</th><th scope="col">Now</th><th scope="col">In the file</th></tr></thead>
        <tbody>{preview.changes.map(({ setting, value }) => <tr key={setting.key}><th scope="row">{setting.label}</th><td>{label(setting, setting.value)}</td><td>{label(setting, value)}</td></tr>)}</tbody>
      </Table> : null}
      {preview?.unknown.length ? <p className="shared-muted-copy">This server does not have these, so they are left out: {preview.unknown.join(", ")}.</p> : null}
    </Dialog>
  </section>;
}
