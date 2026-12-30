import { useEffect, useState } from "react";
import { TranslateIcon as Translate } from "@phosphor-icons/react";
import { getSearchLanguage, saveSearchLanguage, type SearchLanguage } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { languageName } from "./ScanLanguagesSettings";
import { Dropdown } from "./ui/dropdown";
import { Field } from "./ui/field";
import { PanelHeading } from "./ui/panel-heading";
import { Toast } from "./ui/toast";

/** The language a workspace writes in, so that a word is found by its other endings (V0.14.75). */
export function SearchLanguageSettings({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [view, setView] = useState<SearchLanguage | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    getSearchLanguage(accessToken, workspaceId)
      .then((next) => { if (active) setView(next); })
      .catch((requestError) => { if (active) setError(apiMessage(requestError, "The language could not be loaded.")); });
    return () => { active = false; };
  }, [accessToken, workspaceId]);

  async function change(language: string) {
    setIsSaving(true); setError(null);
    try {
      setView(await saveSearchLanguage(accessToken, workspaceId, language));
    } catch (requestError) {
      setError(apiMessage(requestError, "The language could not be saved."));
    } finally { setIsSaving(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading description="Search finds a word by its other endings" icon={Translate} title="Language" />
      <p className="shared-muted-copy">Files already indexed follow a change once they are indexed again.</p>
      <Field label="This workspace is written in">{(control) => <Dropdown disabled={!view || isSaving} id={control.id} onValueChange={(value) => void change(value)} options={(view?.available ?? []).map((code) => ({ label: languageName(code), value: code }))} value={view?.language} />}</Field>
      <Toast kind="error" message={error} />
    </section>
  );
}
