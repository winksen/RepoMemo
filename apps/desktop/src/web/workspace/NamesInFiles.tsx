import { useState } from "react";
import { DataTable } from "../../components/blocks";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { EmptyState } from "../../components/ui/empty-state";
import { workspaceKeys } from "../../lib/queryClient";
import { getSharedNames } from "../../lib/sharedApi";
import { useErrorToast } from "../../lib/useErrorToast";
import { useServerState } from "../../lib/useServerState";
import type { NameInFiles } from "../../types";

/** The people, products, places and terms that several files are about (V0.14.113), each with its files, decisions first. */
export function NamesInFiles({ accessToken, onOpenArtifact, workspaceId }: { accessToken: string; onOpenArtifact: (artifactId: string) => void; workspaceId: string }) {
  const [names, , query] = useServerState<NameInFiles[]>({ key: workspaceKeys.names(workspaceId), fetch: () => getSharedNames(accessToken, workspaceId), initial: [] });
  useErrorToast(query.error, "The names could not be loaded.");
  const [open, setOpen] = useState<NameInFiles | null>(null);
  if (query.isLoading) return null;
  if (!names.length) return <EmptyState description="Names come from the descriptions of files, which an administrator turns on in CAIRN administration, Workspaces." title="No name in several files yet" />;
  return <>
    <DataTable
      columns={[
        { compare: (left, right) => left.name.localeCompare(right.name), header: "Name", key: "name", render: (name) => <button className="rm-map-link" onClick={() => setOpen(name)} type="button">{name.name}</button>, rowHeader: true },
        { compare: (left, right) => left.files.length - right.files.length, header: "Files", key: "files", render: (name) => name.files.length },
      ]}
      empty={{ title: "No name to show" }}
      rowKey={(name) => name.name}
      rows={names}
    />
    <Dialog footer={<DialogCancel label="Close" onClick={() => setOpen(null)} />} onClose={() => setOpen(null)} open={open !== null} title={open?.name ?? ""}>
      <ul>{open?.files.map((file) => <li key={file.artifact_id}><button className="rm-map-link" onClick={() => onOpenArtifact(file.artifact_id)} type="button">{file.title}</button>{file.artifact_type === "decision" ? " · decision" : ""}</li>)}</ul>
    </Dialog>
  </>;
}
