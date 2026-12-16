import { useState } from "react";
import { DonutCard, type DonutRow } from "./blocks";
import type { RepoLanguageShare } from "../types";
import { formatBytes, formatShare } from "../web/format";
import { formatNumber } from "../lib/locale";

/** Languages by share of repository bytes, as the shared donut card: choosing a language brings its slice forward. */
export function LanguageChart({ languages, totalBytes }: { languages: RepoLanguageShare[]; totalBytes: number }) {
  const [selected, setSelected] = useState<string | null>(null);
  const total = totalBytes || languages.reduce((sum, share) => sum + share.bytes, 0);
  if (!languages.length || !total) return <p className="shared-muted-copy">No language data yet.</p>;
  const rows: DonutRow[] = languages.map((share, index) => ({
    id: share.language,
    label: share.language,
    value: share.bytes,
    detail: `${formatNumber(share.files)} ${share.files === 1 ? "file" : "files"}`,
    color: share.language === "Other" ? "var(--color-text-subtle)" : `var(--chart-${(index % 7) + 1})`,
  }));
  return <DonutCard
    legendLabel="Languages"
    mark={(row) => <span aria-hidden="true" className="rm-language-swatch" style={{ background: row.color }} />}
    metric={{ label: "Languages by size", unit: "of the code", empty: "No language data", format: formatBytes }}
    onSelect={setSelected}
    percent={formatShare}
    rows={rows}
    selected={selected}
  />;
}
