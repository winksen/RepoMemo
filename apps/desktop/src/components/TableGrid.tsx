import { useEffect, useRef, useState, type ReactNode } from "react";
import { getSharedTableRows, type TableRows } from "../lib/sharedApi";
import { columnLetters } from "../lib/documents";
import { formatNumber } from "../lib/locale";
import { apiMessage } from "../web/format";
import { Input } from "./ui/input";
import { SegmentedControl } from "./ui/segmented-control";
import { showToast } from "./ui/toast";

/** A sheet as a grid whose rows arrive a page at a time, sorted and filtered by the server (V0.14.147).
 *  `fallback` is shown for a file with no stored table. */
export function TableGrid({ accessToken, artifactId, fallback }: { accessToken: string; artifactId: string; fallback: ReactNode }) {
  const [sheet, setSheet] = useState(0);
  const [sort, setSort] = useState<{ column: number; descending: boolean } | null>(null);
  const [filter, setFilter] = useState("");
  const [data, setData] = useState<TableRows | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  // Only the answer to the newest request is kept.
  const asked = useRef(0);

  function load(offset: number) {
    const request = ++asked.current;
    setIsLoading(true);
    getSharedTableRows(accessToken, artifactId, { sheet, offset, sort: sort?.column, descending: sort?.descending, filter })
      .then((next) => { if (request === asked.current) setData((current) => offset && current ? { ...next, rows: [...current.rows, ...next.rows] } : next); })
      .catch((error) => { if (request === asked.current) { showToast("error", apiMessage(error, "The rows could not be loaded.")); setData((current) => current ?? { sheets: [], columns: [], rows: [], total: 0 }); } })
      .finally(() => { if (request === asked.current) setIsLoading(false); });
  }

  useEffect(() => {
    const timer = window.setTimeout(() => load(0), filter ? 250 : 0);
    return () => window.clearTimeout(timer);
  }, [accessToken, artifactId, sheet, sort, filter]);

  if (!data) return <p className="shared-muted-copy">Loading the rows…</p>;
  if (!data.sheets.length) return <>{fallback}</>;
  const columns = data.columns.map((name, index) => name || columnLetters(index));
  return (
    <div className="shared-sheet">
      <div className="shared-sheet-tabs">
        {data.sheets.length > 1 ? <SegmentedControl aria-label="Sheets" followFocus onValueChange={(next) => { setSheet(Number(next)); setSort(null); }} options={data.sheets.map((name, index) => ({ label: name, value: String(index) }))} value={String(sheet)} /> : null}
        <Input aria-label="Filter rows" onChange={(event) => setFilter(event.target.value)} placeholder="Filter rows" type="search" value={filter} />
        <span className="shared-muted-copy" role="status">{formatNumber(data.total)} {data.total === 1 ? "row" : "rows"}</span>
      </div>
      <div aria-label="Table" className="shared-sheet-scroll" onScroll={(event) => { const box = event.currentTarget; if (!isLoading && data.rows.length < data.total && box.scrollTop + box.clientHeight > box.scrollHeight - 300) load(data.rows.length); }} role="region" tabIndex={0}>
        <table>
          <thead><tr>{columns.map((name, index) => <th aria-sort={sort?.column === index ? (sort.descending ? "descending" : "ascending") : "none"} key={index} scope="col"><button className="shared-sheet-sort" onClick={() => setSort(sort?.column === index ? (sort.descending ? null : { column: index, descending: true }) : { column: index, descending: false })} type="button">{name}{sort?.column === index ? (sort.descending ? " ↓" : " ↑") : ""}</button></th>)}</tr></thead>
          <tbody>{data.rows.map((row, rowIndex) => <tr key={rowIndex}>{columns.map((_, columnIndex) => <td key={columnIndex}>{row[columnIndex] ?? ""}</td>)}</tr>)}</tbody>
        </table>
      </div>
    </div>
  );
}
