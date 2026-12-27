import { useEffect, useState } from "react";
import { MagnifyingGlass } from "@phosphor-icons/react";
import { getSharedSearchHealth } from "../lib/sharedApi";
import type { SearchHealth } from "../types";
import { apiMessage } from "../web/format";
import { formatNumber } from "../lib/locale";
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

  if (!health) return null;
  return (
    <section aria-labelledby="search-health-title" className="shared-settings-group">
      <PanelHeading description="The last 90 days, without names" icon={MagnifyingGlass} id="search-health-title" title="Looked for, not found" />
      {health.gaps.length ? <ul aria-label="Searches that found nothing" className="shared-version-list">
        {health.gaps.map((gap) => <li key={gap.query}>
          <div><strong>{gap.query}</strong><small>{formatNumber(gap.searches)} {gap.searches === 1 ? "search" : "searches"} by {formatNumber(gap.people)} {gap.people === 1 ? "person" : "people"}</small></div>
        </li>)}
      </ul> : <p className="shared-muted-copy">Every search found something.</p>}
    </section>
  );
}
