import { TimerIcon as Timer } from "@phosphor-icons/react";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Table } from "../../components/ui/table";
import { systemKeys } from "../../lib/queryClient";
import { getSlowStatements, type SlowStatement } from "../../lib/sharedApi";
import { count, useSystemData } from "./shared";

/** The statements that took the most time today, to name in a report (V0.12.189). Nothing is shown on a day without one. */
export function SlowStatements({ accessToken }: { accessToken: string }) {
  const [statements] = useSystemData<SlowStatement[]>(systemKeys.slowStatements(), () => getSlowStatements(accessToken));
  if (!statements?.length) return null;
  return <section className="shared-settings-group">
    <PanelHeading description="over 0.1 seconds, today" icon={Timer} title="Slow database statements" />
    <Table>
      <thead><tr><th scope="col">Statement</th><th scope="col">Times slow</th><th scope="col">In all</th><th scope="col">Longest</th></tr></thead>
      <tbody>{statements.map((statement) => <tr key={statement.sql}>
        <td><details><summary><code>{statement.sql.length > 90 ? `${statement.sql.slice(0, 90)}…` : statement.sql}</code></summary><pre>{[statement.sql, "", ...statement.plan].join("\n")}</pre></details></td>
        <td>{count(statement.count)}</td><td>{(statement.total_ms / 1000).toFixed(1)} s</td><td>{(statement.longest_ms / 1000).toFixed(1)} s</td>
      </tr>)}</tbody>
    </Table>
  </section>;
}
