import { useEffect, useState } from "react";
import { MagnifyingGlassIcon as MagnifyingGlass } from "@phosphor-icons/react";
import { createSharedCollaborationTask, getSharedSearchHealth } from "../lib/sharedApi";
import type { SearchGap, SearchHealth } from "../types";
import { apiMessage } from "../web/format";
import { formatNumber } from "../lib/locale";
import { Button } from "./ui/button";
import { Table } from "./ui/table";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

/** What people searched for and did not find, without their names (V0.14.143). */
export function SearchHealthPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [health, setHealth] = useState<SearchHealth | null>(null);

  useEffect(() => {
    let active = true;
    getSharedSearchHealth(accessToken, workspaceId)
      .then((next) => { if (active) setHealth(next); })
      .catch((error) => { if (active) showToast("error", apiMessage(error, "The unanswered searches could not be loaded.")); });
    return () => { active = false; };
  }, [accessToken, workspaceId]);

  const [asked, setAsked] = useState<string[]>([]);
  const [isAsking, setIsAsking] = useState(false);

  /** A task that says what was looked for, so whoever writes the evidence knows what was asked (V0.14.144). */
  async function makeTask(gap: SearchGap) {
    setIsAsking(true);
    try {
      await createSharedCollaborationTask(accessToken, workspaceId, {
        title: `Add evidence: ${gap.query}`.slice(0, 200),
        description: `People searched for “${gap.query}” and found nothing (${gap.searches} ${gap.searches === 1 ? "search" : "searches"} in the last 90 days). Add or write the file that answers it.`,
        status: "open",
        priority: "medium",
      });
      setAsked((current) => [...current, gap.query]);
      showToast("success", "Task made. Assign it on the Tasks page.");
    } catch (error) {
      showToast("error", apiMessage(error, "The task could not be made."));
    } finally {
      setIsAsking(false);
    }
  }

  if (!health) return null;
  return (
    <section aria-labelledby="search-health-title" className="shared-settings-group">
      <PanelHeading description="The last 90 days, without names" icon={MagnifyingGlass} id="search-health-title" title="Looked for, not found" />
      {health.gaps.length ? <ul aria-label="Searches that found nothing" className="shared-version-list">
        {health.gaps.map((gap) => <li key={gap.query}>
          <div><strong>{gap.query}</strong><small>{formatNumber(gap.searches)} {gap.searches === 1 ? "search" : "searches"} by {formatNumber(gap.people)} {gap.people === 1 ? "person" : "people"}</small></div>
          <div className="shared-version-actions">{asked.includes(gap.query) ? <span className="shared-muted-copy">Task made</span> : <Button disabled={isAsking} onClick={() => void makeTask(gap)} type="button" variant="secondary">Make a task</Button>}</div>
        </li>)}
      </ul> : <p className="shared-muted-copy">Every search found something.</p>}
      {health.weeks.length ? <Table aria-label="Searches by week">
        <thead><tr><th scope="col">Week of</th><th className="rm-table-number" scope="col">Searches</th><th scope="col">Found nothing</th></tr></thead>
        <tbody>{health.weeks.map((week) => <tr key={week.week}>
          <th scope="row">{week.week}</th>
          <td className="rm-table-number">{formatNumber(week.searches)}</td>
          <td><meter aria-label={`Share that found nothing, week of ${week.week}`} max={week.searches} value={week.empty} /> {Math.round((week.empty / week.searches) * 100)}%</td>
        </tr>)}</tbody>
      </Table> : null}
    </section>
  );
}
