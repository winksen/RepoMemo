import { CalendarBlankIcon as CalendarBlank } from "@phosphor-icons/react";
import { Badge } from "../../components/ui/badge";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Table } from "../../components/ui/table";
import type { SystemOverview } from "../../types";
import { formatDuration, formatTime } from "../format";

/** What the server does by itself, in one list; what is late or failed stands out (V0.12.205). */
export function ScheduledPanel({ works }: { works: SystemOverview["background"]["scheduled"] }) {
  return <section className="shared-settings-group">
    <PanelHeading icon={CalendarBlank} title="Scheduled work" />
    <Table>
      <thead><tr><th scope="col">Work</th><th scope="col">Every</th><th scope="col">Last run</th><th scope="col">Next run</th><th scope="col">Result</th></tr></thead>
      <tbody>{works.map((work) => <tr key={work.name}>
        <th scope="row">{work.name}{work.needs_a_look ? <> <Badge>Needs a look</Badge></> : null}</th>
        <td>{work.every_seconds === null ? "off" : formatDuration(work.every_seconds)}</td>
        <td>{work.last_run_at ? formatTime(work.last_run_at) : "—"}</td><td>{work.next_run_at ? formatTime(work.next_run_at) : "—"}</td><td>{work.result}</td>
      </tr>)}</tbody>
    </Table>
  </section>;
}
