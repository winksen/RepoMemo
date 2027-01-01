// A linked folder's files come from the server as paths; these make folders of them again (V0.15.64).

/** What a folder holds at `path` ("" for its top): the folders there, with the files below each, and its own files. */
export function listAt<T extends { path: string }>(files: T[], path: string): { folders: Array<{ name: string; files: number }>; files: T[] } {
  const prefix = path ? `${path}/` : "";
  const below = new Map<string, number>();
  const here: T[] = [];
  for (const file of files) {
    if (!file.path.startsWith(prefix)) continue;
    const rest = file.path.slice(prefix.length);
    const slash = rest.indexOf("/");
    if (slash < 0) here.push(file);
    else below.set(rest.slice(0, slash), (below.get(rest.slice(0, slash)) ?? 0) + 1);
  }
  return { folders: [...below].map(([name, count]) => ({ name, files: count })).sort((a, b) => a.name.localeCompare(b.name)), files: here };
}

/** Where the ledger is when it is inside a linked folder, kept where the open folder's id is. */
export function linkedId(sourceId: string, path = "") {
  return `linked:${sourceId}/${path}`;
}

export function linkedLocation(id: string | null): { sourceId: string; path: string } | null {
  if (!id?.startsWith("linked:")) return null;
  const slash = id.indexOf("/");
  return { sourceId: id.slice("linked:".length, slash), path: id.slice(slash + 1) };
}
