import { describe, expect, it } from "vitest";
import { staleKeys } from "../lib/accountStream";
import { accountKeys, workspaceKeys } from "../lib/queryClient";

describe("what the account stream makes old", () => {
  it("refreshes the menu and My work for a notification, and the inbox too for a proposal", () => {
    const mention = staleKeys({ type: "notification", kind: "mention", workspace_id: "w1" }, "u1");
    expect(mention).toEqual([accountKeys.notifications("u1"), accountKeys.myWork("u1")]);
    expect(staleKeys({ type: "notification", kind: "cairn_proposal", workspace_id: "w1" }, "u1")).toContainEqual(workspaceKeys.cairnInbox);
  });
  it("refreshes the chats when a run ends, and everything after a gap", () => {
    expect(staleKeys({ type: "run", workspace_id: "w1", conversation_id: "c1", state: "completed" }, "u1")).toEqual([workspaceKeys.cairnChats]);
    expect(staleKeys({ type: "resync" }, "u1")).toHaveLength(4);
  });
});
