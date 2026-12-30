import { useEffect, useState } from "react";
import { ScanIcon as Scan } from "@phosphor-icons/react";
import { getTextRecognition, saveTextRecognition, type TextRecognition } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { PanelHeading } from "./ui/panel-heading";
import { Switch } from "./ui/switch";
import { Toast } from "./ui/toast";

/** `fra` is French; a name Tesseract made up, such as `chi_sim`, falls back to itself. */
export function languageName(code: string): string {
  try {
    return new Intl.DisplayNames(["en"], { type: "language" }).of(code.replace("chi_sim", "zh-Hans").replace("chi_tra", "zh-Hant")) ?? code;
  } catch { return code; }
}

/** The languages text recognition reads a workspace's scans in (V0.14.22). */
export function ScanLanguagesSettings({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [view, setView] = useState<TextRecognition | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    getTextRecognition(accessToken, workspaceId)
      .then((next) => { if (active) setView(next); })
      .catch((requestError) => { if (active) setError(apiMessage(requestError, "The languages of scans could not be loaded.")); });
    return () => { active = false; };
  }, [accessToken, workspaceId]);

  async function change(language: string, on: boolean) {
    if (!view) return;
    setIsSaving(true); setError(null);
    try {
      setView(await saveTextRecognition(accessToken, workspaceId, on ? [...view.languages, language] : view.languages.filter((one) => one !== language)));
    } catch (requestError) {
      setError(apiMessage(requestError, "The languages of scans could not be saved."));
    } finally { setIsSaving(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="Text recognition of scanned pages" icon={Scan} title="Languages of scans" />
      {view && view.available.length === 0
        ? <p className="shared-muted-copy">This server does not read scans. Whoever runs it can install Tesseract and set REPOMEMO_TESSERACT.</p>
        : <p className="shared-muted-copy">Fewer is faster and makes fewer mistakes. Files already indexed change once they are indexed again.</p>}
      {view?.available.map((language) => (
        <Switch checked={view.languages.includes(language)} disabled={isSaving} key={language} label={languageName(language)} onCheckedChange={(on) => void change(language, on)} />
      ))}
      <Toast kind="error" message={error} />
    </section>
  );
}
