/** What a filter typed in the search box may say: values to choose from, any text, or a day. */
export type FilterValues = { label: string; value: string }[] | "text" | "day";

export interface TypedFilter { name: string; value: string }

// A phrase in quotes stays as it is; `in:"Release notes"` is a filter.
const PARTS = /(^|\s)([a-z]+):("[^"]*"|[^\s"]+)|"[^"]*"/gi;

/** Takes the filters out of a typed search (V0.14.87). One whose value is not known stays among the words. */
export function takeFilters(text: string, known: Record<string, FilterValues>): { text: string; filters: TypedFilter[] } {
  const filters: TypedFilter[] = [];
  const rest = text.replace(PARTS, (whole, space: string | undefined, name: string | undefined, typed: string | undefined) => {
    const values = name && Object.keys(known).includes(name.toLowerCase()) ? known[name.toLowerCase()] : null;
    if (!values || !name || !typed) return whole;
    const wanted = typed.replace(/"/g, "").trim();
    const value = values === "text" ? wanted
      : values === "day" ? /^\d{4}-\d{2}-\d{2}$/.exec(wanted)?.[0]
      : values.find((one) => [one.value, one.label].some((word) => word.toLowerCase() === wanted.toLowerCase()))?.value;
    if (!value) return whole;
    filters.push({ name: name.toLowerCase(), value });
    return space ?? "";
  });
  return { text: rest.replace(/\s+/g, " ").trim(), filters };
}

/** What the search box offers while the last word is a filter, or the start of one: the whole text with it completed. */
export function completeFilter(text: string, known: Record<string, FilterValues>): string[] {
  const start = /(?:^|\s)([a-z]+:?[^\s:]*|[a-z]+:"[^"]*)$/i.exec(text)?.[1];
  if (!start) return [];
  const before = text.slice(0, text.length - start.length);
  const [name, typed] = start.split(":");
  if (typed === undefined) return name.length < 2 ? [] : Object.keys(known).filter((one) => one.startsWith(name.toLowerCase())).map((one) => `${before}${one}:`);
  const values = Object.keys(known).includes(name.toLowerCase()) ? known[name.toLowerCase()] : [];
  if (typeof values === "string") return [];
  const wanted = typed.replace(/"/g, "").toLowerCase();
  return values.filter((one) => one.label.toLowerCase().includes(wanted)).slice(0, 20)
    .map((one) => `${before}${name}:${/\s/.test(one.label) ? `"${one.label}"` : one.label}`);
}
