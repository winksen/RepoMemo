import { useState } from "react";
import { Dropdown } from "../components/ui/dropdown";
import { showToast } from "../components/ui/toast";
import { getSharedArtifactKind, setSharedArtifactKind } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import type { ArtifactKind } from "../types";
import { apiMessage, artifactTypeLabel } from "./format";

const RULES: Record<string, string> = {
  front_matter: "from its front matter",
  folder: "from its folder",
  file_name: "from its file name",
  title: "from its title",
};

const CHOSEN: Record<string, string> = { decision: "Decision", runbook: "Runbook", incident: "Incident", api_spec: "API spec" };

/** A file's kind in its provenance: what it is, why, and for a writer the way to say otherwise. */
export function ArtifactKindRow({ accessToken, workspaceId, artifactId, canWrite }: {
  accessToken: string;
  workspaceId: string;
  artifactId: string;
  canWrite: boolean;
}) {
  const [kind, setKind] = useServerState<ArtifactKind | null>({
    key: workspaceKeys.artifactKind(workspaceId, artifactId), fetch: () => getSharedArtifactKind(accessToken, artifactId), initial: null,
  });
  const [saving, setSaving] = useState(false);
  if (!kind?.changeable) return null;
  const value = kind.artifact_type in CHOSEN ? kind.artifact_type : "document";
  const why = kind.set_by ? `chosen by ${kind.set_by}` : kind.rule ? RULES[kind.rule] : null;

  async function choose(next: string) {
    setSaving(true);
    try {
      setKind(await setSharedArtifactKind(accessToken, artifactId, next));
      showToast("success", "Kind saved.");
    } catch (error) {
      showToast("error", apiMessage(error));
    } finally {
      setSaving(false);
    }
  }

  return <div><dt>Kind</dt><dd>
    {canWrite
      ? <Dropdown aria-label="Kind" disabled={saving} onValueChange={(next) => void choose(next)} options={[{ value: "document", label: "Plain file" }, ...Object.entries(CHOSEN).map(([option, label]) => ({ value: option, label }))]} value={value} />
      : CHOSEN[kind.artifact_type] ?? artifactTypeLabel(kind.artifact_type)}
    {why ? <span className="shared-muted-copy"> {why}</span> : null}
  </dd></div>;
}
