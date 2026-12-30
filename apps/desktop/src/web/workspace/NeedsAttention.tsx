import * as PopoverPrimitive from "@radix-ui/react-popover";
import { useState } from "react";
import { WarningIcon as Warning } from "@phosphor-icons/react";
import { Button } from "../../components/ui/button";
import { ICON_SIZE } from "../../components/ui/icon";
import { navigate, routePath } from "../router";
import { useIndexFailures, useMetrics, useReviewQueue } from "./data";

/**
 * What needs someone in this workspace (V0.11.397): items waiting for review, files that could not be indexed and overdue tasks,
 * each with the one place that fixes it. A button in the overview's header (V0.14.225), absent while nothing waits.
 */
export function NeedsAttention({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [queue] = useReviewQueue(accessToken, workspaceId);
  const [failures] = useIndexFailures(accessToken, workspaceId);
  const [metrics] = useMetrics(accessToken, workspaceId);
  const [open, setOpen] = useState(false);
  const failed = Object.values(failures ?? {});
  const waiting = queue?.items.length ?? 0;
  const overdue = metrics?.overdue_task_count ?? 0;
  const go = (to: string) => { setOpen(false); navigate(to); };
  const section = (name: "review" | "tasks") => routePath({ name: "workspace", workspaceId, section: name });
  const rows = [
    ...failed.slice(0, 3).map((failure) => ({ key: `failed-${failure.artifact_id}`, text: `A file could not be indexed: ${failure.message}`, action: <Button onClick={() => go(routePath({ name: "artifact", workspaceId, artifactId: failure.artifact_id }))} type="button" variant="secondary">Open the file</Button> })),
    ...(failed.length > 3 ? [{ key: "failed-more", text: `${failed.length - 3} more files could not be indexed.`, action: null }] : []),
    ...(waiting ? [{ key: "review", text: `${waiting} ${waiting === 1 ? "item waits" : "items wait"} for review.`, action: <Button onClick={() => go(section("review"))} type="button" variant="secondary">Open review</Button> }] : []),
    ...(overdue ? [{ key: "overdue", text: `${overdue} ${overdue === 1 ? "task is" : "tasks are"} overdue.`, action: <Button onClick={() => go(section("tasks"))} type="button" variant="secondary">Open tasks</Button> }] : []),
  ];
  if (!rows.length) return null;
  return <PopoverPrimitive.Root onOpenChange={setOpen} open={open}>
    <PopoverPrimitive.Trigger asChild>
      <Button type="button" variant="secondary"><Warning size={ICON_SIZE.md} /> Needs attention ({rows.length})</Button>
    </PopoverPrimitive.Trigger>
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content align="end" aria-label="Needs attention" className="rm-checklist-popover" collisionPadding={12} sideOffset={8}>
        <ul className="shared-needs-attention-list">{rows.map((row) => <li key={row.key}><span>{row.text}</span>{row.action}</li>)}</ul>
      </PopoverPrimitive.Content>
    </PopoverPrimitive.Portal>
  </PopoverPrimitive.Root>;
}
