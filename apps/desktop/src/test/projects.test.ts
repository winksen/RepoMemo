import { describe, expect, it } from "vitest";
import { projectBody } from "../lib/sharedApi";
import { pageKey, pageTitle } from "../web/pageTitle";
import { parseRoute, projectPath, routePath } from "../web/router";
import { WORKSPACE_SECTIONS } from "../web/constants";
import { projectProgress, projectStatusLabel } from "../web/workspace/ProjectsSection";

describe("a project save", () => {
  it("names only what is set, so an owner or a date is left alone unless said", () => {
    expect(projectBody({ name: "Launch", goal: "Ship it" })).toEqual({ name: "Launch", goal: "Ship it" });
    expect(projectBody({ name: "Launch", goal: "", status: "on_hold", ownerUserId: "u1", targetDate: "2026-12-31" })).toEqual({ name: "Launch", goal: "", status: "on_hold", owner_user_id: "u1", target_date: "2026-12-31" });
  });
  it("takes an owner or a date away with an empty value", () => {
    expect(projectBody({ name: "Launch", goal: "", ownerUserId: "", targetDate: "" })).toMatchObject({ owner_user_id: "", target_date: "" });
  });
});

describe("a project in words", () => {
  it("says its status, and that an archived one is archived", () => {
    expect(projectStatusLabel({ status: "on_hold", archived_at: null })).toBe("On hold");
    expect(projectStatusLabel({ status: "active", archived_at: "2026-12-02T10:00:00Z" })).toBe("Archived");
  });
  it("says how much is done", () => {
    expect(projectProgress({ task_count: 0, open_task_count: 0 })).toBe("No tasks yet");
    expect(projectProgress({ task_count: 8, open_task_count: 3 })).toBe("5 of 8 tasks done");
  });
});

describe("the Projects tab and page", () => {
  it("is one of the sections, after Tasks, so a template can order it", () => {
    expect(WORKSPACE_SECTIONS).toContain("projects");
    expect(WORKSPACE_SECTIONS.indexOf("projects")).toBe(WORKSPACE_SECTIONS.indexOf("tasks") + 1);
    expect(parseRoute("/spaces/w1/projects")).toEqual({ name: "workspace", workspaceId: "w1", section: "projects" });
  });
  it("has a page at the project's id, with a title and a key", () => {
    expect(projectPath("w1", "p 1")).toBe("/spaces/w1/projects/p%201");
    const route = parseRoute("/spaces/w1/projects/p1");
    expect(route).toEqual({ name: "project", workspaceId: "w1", projectId: "p1" });
    expect(routePath({ name: "project", workspaceId: "w1", projectId: "p1" })).toBe("/spaces/w1/projects/p1");
    expect(pageTitle(route, { project: "Launch", workspace: "Ops" })).toBe("Launch · Ops");
    expect(pageKey(route)).toBe("project:p1");
  });
});
