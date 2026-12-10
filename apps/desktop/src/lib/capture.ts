/** The title of a captured note: its first line, cut to fit a list. */
export function captureTitle(text: string): string {
  const line = text.split("\n").map((part) => part.replace(/^#+\s*/, "").trim()).find(Boolean) ?? "";
  if (!line) return "Captured note";
  return line.length > 80 ? `${line.slice(0, 79).trimEnd()}…` : line;
}

/** The list with the one captured to last at the top. */
export function lastUsedFirst<Item>(items: Item[], id: (item: Item) => string, lastId: string | null): Item[] {
  return [...items].sort((a, b) => Number(id(b) === lastId) - Number(id(a) === lastId));
}
