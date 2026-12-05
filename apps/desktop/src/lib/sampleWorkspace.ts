// A sample workspace to try (V0.11.59): made from the same routes a person would use, from text bundled here, so it needs no AI
// and no route of its own. Its name starts with `Sample: `, which is the label and what offers the one-step delete.
import type { SharedWorkspace } from "../types";
import {
  approveSharedMemoryCard,
  bulkSharedTasks,
  createSharedCollaborationTask,
  createSharedMemoryCard,
  createSharedMilestone,
  createSharedProject,
  createSharedWorkspace,
  uploadSharedArtifact,
} from "./sharedApi";

export const SAMPLE_PREFIX = "Sample: ";
export const SAMPLE_NAME = `${SAMPLE_PREFIX}Harbour launch`;
export const SAMPLE_TEMPLATE = "software-engineering";

export function isSampleWorkspace(name: string): boolean {
  return name.startsWith(SAMPLE_PREFIX);
}

export const SAMPLE_FILES: Array<{ name: string; text: string }> = [
  {
    name: "launch-plan.md",
    text: "# Harbour launch plan\n\nA made-up project, for trying RepoMemo. Harbour is a booking page for a small marina.\n\n## Goal\n\nVisitors book a berth online before the summer season.\n\n## Out of scope\n\nPayments. Berths are paid for at the office.\n",
  },
  {
    name: "decisions.md",
    text: "# Decisions\n\n## A booking is held for 24 hours\n\nA booking that is not confirmed within 24 hours is released, so that an abandoned form does not block a berth.\n\n## One time zone\n\nAll times are the marina's local time.\n",
  },
  {
    name: "support-notes.md",
    text: "# Support notes\n\n- A visitor who did not get the confirmation message should check the address and ask for it again.\n- A released booking cannot be restored; the visitor books again.\n",
  },
];

const SAMPLE_TASKS = [
  { title: "Write the booking form", description: "Name, boat length, arrival and departure." },
  { title: "Release unconfirmed bookings after 24 hours", description: "See decisions.md." },
  { title: "Draft the confirmation message", description: "Plain words, with the marina's phone number." },
];

export interface SampleResult {
  workspace: SharedWorkspace;
  /** What could not be added; the workspace itself exists. */
  missing: string[];
}

/** Makes the sample workspace. A failure before the workspace exists is thrown; after that, each part is added if it can be. */
export async function createSampleWorkspace(accessToken: string, organizationId: string): Promise<SampleResult> {
  const workspace = await createSharedWorkspace(accessToken, organizationId, SAMPLE_NAME, SAMPLE_TEMPLATE);
  const workspaceId = workspace.workspace.id;
  const missing: string[] = [];
  const attempt = async (what: string, run: () => Promise<unknown>) => {
    try {
      await run();
    } catch {
      if (!missing.includes(what)) missing.push(what);
    }
  };

  let decisionsId: string | null = null;
  for (const file of SAMPLE_FILES) {
    await attempt("the files", async () => {
      const artifact = await uploadSharedArtifact(accessToken, workspaceId, new File([file.text], file.name, { type: "text/markdown" }));
      if (file.name === "decisions.md") decisionsId = artifact.id;
    });
  }

  await attempt("the verified memory card", async () => {
    const card = await createSharedMemoryCard(accessToken, workspaceId, {
      title: "Unconfirmed bookings are released after 24 hours",
      bodyMarkdown: "A booking that is not confirmed within 24 hours is released, so that an abandoned form does not block a berth.",
      source: "Sample",
      citations: decisionsId
        ? [{ artifact_id: decisionsId, chunk_id: null, title: "decisions.md", path: "decisions.md", start_line: 3, end_line: 5, confidence: null }]
        : [],
    });
    // A new card is at revision 1. An organization that requires another reviewer refuses this, and the card stays unverified.
    await approveSharedMemoryCard(accessToken, card.id, 1, "Sample content");
  });

  await attempt("the project and its tasks", async () => {
    const project = await createSharedProject(accessToken, workspaceId, { name: "Online booking", goal: "Visitors book a berth online before the summer season." });
    const milestone = await createSharedMilestone(accessToken, project.id, { name: "First booking", description: "One booking made from start to finish.", dueDate: "", completionRule: "all_tasks" });
    const tasks = [];
    for (const task of SAMPLE_TASKS) {
      tasks.push(await createSharedCollaborationTask(accessToken, workspaceId, { ...task, status: "open", priority: "medium" }));
    }
    await bulkSharedTasks(accessToken, workspaceId, { tasks: tasks.map(({ id, version }) => ({ id, version })), changes: { milestone_id: milestone.id }, dryRun: false });
  });

  return { workspace, missing };
}
