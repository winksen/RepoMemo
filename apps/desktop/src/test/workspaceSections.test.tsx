import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../web/workspace/data", () => ({ useTemplate: vi.fn(), useReviewQueue: vi.fn() }));
vi.mock("../web/router", async (original) => ({ ...(await original<typeof import("../web/router")>()), navigate: vi.fn() }));

import type { Organization, SharedWorkspace, WorkspaceTemplateView } from "../types";
import { WORKSPACE_SECTIONS } from "../web/constants";
import { OrganizationRail, WorkspaceTopbar } from "../web/Organization";
import { OrganizationNavigationContext } from "../web/navigation";
import { artifactKindLabel, artifactTypeLabel } from "../web/format";
import { pageTitle } from "../web/pageTitle";
import { paletteEntries } from "../web/paletteEntries";
import { navigate, parseRoute, workspaceHomePath } from "../web/router";
import { arrangeSections } from "../web/templateSections";
import { WorkspaceLanding } from "../web/WorkspaceLanding";
import { useReviewQueue, useTemplate } from "../web/workspace/data";

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(useReviewQueue).mockReturnValue([null, vi.fn(), {} as never]);
});
afterEach(cleanup);

const knowledgeBase = {
  primary: ["overview", "documents", "retrieval", "evidence", "review", "health", "memory", "tasks", "people", "settings"],
  more: ["map", "repositories"],
  landing: "documents",
};

describe("arrangeSections", () => {
  it("keeps search, evidence and review visible without a template, including the current section", () => {
    expect(arrangeSections(null, "overview", true).tabs).toEqual(["overview", "retrieval", "evidence", "review"]);
    expect(arrangeSections(undefined, "overview", false).more).toEqual(WORKSPACE_SECTIONS.filter((section) => !["overview", "retrieval", "evidence", "review", "people", "settings"].includes(section)));
    expect(arrangeSections(null, "tasks", true).tabs).toEqual(["overview", "retrieval", "evidence", "review", "tasks"]);
  });

  it("follows the template's order and keeps its lesser sections for the More menu", () => {
    const arranged = arrangeSections(knowledgeBase, "overview", true);
    expect(arranged.tabs).toEqual(knowledgeBase.primary);
    expect(arranged.more).toEqual(["map", "repositories"]);
  });

  it("keeps the administrators' sections for administrators whatever the template says", () => {
    const arranged = arrangeSections(knowledgeBase, "overview", false);
    expect(arranged.tabs).toEqual(knowledgeBase.primary.filter((section) => section !== "people" && section !== "settings"));
    expect(arranged.tabs.concat(arranged.more)).not.toContain("settings");
    // Even a template that puts them under More does not show them to a member.
    expect(arrangeSections({ primary: ["overview"], more: ["people", "settings", "map"], landing: "overview" }, "overview", false).more).toEqual(["map"]);
  });

  it("shows the open section as a tab even when the template keeps it under More", () => {
    const arranged = arrangeSections(knowledgeBase, "map", true);
    expect(arranged.tabs[arranged.tabs.length - 1]).toBe("map");
    expect(arranged.more).toEqual(["repositories"]);
    // Opening a section that is already a tab changes nothing.
    expect(arrangeSections(knowledgeBase, "tasks", true).tabs).toEqual(knowledgeBase.primary);
  });

  it("gives a tab to a section the template does not name, ignores one this client has no page for and drops repeats", () => {
    const arranged = arrangeSections({ primary: ["review", "dashboard", "review"], more: ["map"], landing: "review" }, "overview", true);
    expect(arranged.tabs.slice(0, 1)).toEqual(["review"]);
    expect(arranged.tabs).toContain("overview");
    expect(arranged.tabs).not.toContain("dashboard" as never);
    expect(arranged.tabs.filter((section) => section === "review")).toHaveLength(1);
    expect([...arranged.tabs, ...arranged.more].sort()).toEqual([...WORKSPACE_SECTIONS].sort());
    // A section named in both lists (a server never sends that) is kept under More only.
    const both = arrangeSections({ primary: ["map"], more: ["map"], landing: "overview" }, "overview", true);
    expect(both.more).toEqual(["map"]);
    expect(both.tabs).not.toContain("map");
  });
});

it("lists workspaces in the rail, opens the chosen one and folds a long list behind Show more", () => {
  const navigation = { activeOrganizationId: null, isCreatingOrganization: false, selectOrganization: vi.fn(), startCreatingOrganization: vi.fn(), cancelOrganizationCreation: vi.fn() };
  const named = (id: string, name: string) => ({ ...workspace("owner"), workspace: { ...workspace("owner").workspace, id, name } });
  const many = [named("w1", "Alpha"), named("w2", "Research"), named("w3", "Three"), named("w4", "Four"), named("w5", "Five"), named("w6", "Six"), named("w7", "Seven"), named("w8", "Eight"), named("w9", "Nine"), named("w10", "Ten"), named("w11", "Eleven"), named("w12", "Twelve")];
  render(<OrganizationNavigationContext.Provider value={navigation}><OrganizationRail organizations={[] as Organization[]} workspaceId="w1" workspaces={many} /></OrganizationNavigationContext.Provider>);
  expect(screen.getByRole("button", { name: "Alpha" }).getAttribute("aria-current")).toBe("page");
  expect(screen.queryByRole("button", { name: "Eleven" })).toBeNull();
  expect(screen.getByRole("button", { name: "Ten" })).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Research" }));
  expect(navigate).toHaveBeenCalledWith("/spaces/w2");
  fireEvent.click(screen.getByRole("button", { name: "Show more (2)" }));
  expect(screen.getByRole("button", { name: "Twelve" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "Show less" })).toBeTruthy();
  expect(screen.getByText("Workspaces")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Workspaces" })).toBeNull();
});

describe("opening a workspace by its address alone", () => {
  const query = (isError: boolean) => ({ isError }) as never;

  it("names no section in the address that opens a workspace, and reads one without a section as the landing request", () => {
    expect(workspaceHomePath("w 1")).toBe("/spaces/w%201");
    expect(parseRoute("/spaces/w1")).toMatchObject({ name: "workspace", workspaceId: "w1", landing: true });
    expect(parseRoute("/spaces/w1/review")).toEqual({ name: "workspace", workspaceId: "w1", section: "review" });
  });

  it("replaces its own address with Overview at once, whatever the template's landing section", () => {
    vi.mocked(useTemplate).mockReturnValue([templateView(knowledgeBase), vi.fn(), query(false)]);
    render(<WorkspaceLanding workspaceId="w1" />);
    expect(screen.queryByRole("status")).toBeNull();
    expect(navigate).toHaveBeenCalledTimes(1);
    expect(navigate).toHaveBeenCalledWith("/spaces/w1/overview", true);
  });
});

describe("the command palette's sections", () => {
  const input = (role: SharedWorkspace["role"], sections?: WorkspaceTemplateView["sections"]) => ({
    query: "", workspaces: [workspace(role)], assistantWorkspace: undefined, currentWorkspace: workspace(role),
    files: [], cards: [], canAdministerSystem: false, sections,
  });
  const labels = (entries: ReturnType<typeof paletteEntries>) => entries.filter((entry) => entry.group === "This workspace").map((entry) => entry.label);

  it("lists them in the usual order without a template", () => {
    expect(labels(paletteEntries(input("owner")))).toEqual(["New note", "Overview", "Retrieval", "Evidence", "Review queue", "Documents", "Repositories", "Map", "Health", "Memory", "Tasks", "People", "Workspace settings"]);
  });

  it("lists the tabs in the template's order and the sections kept under More after them", () => {
    expect(labels(paletteEntries(input("owner", knowledgeBase)))).toEqual(["New note", "Overview", "Documents", "Retrieval", "Evidence", "Review queue", "Health", "Memory", "Tasks", "People", "Workspace settings", "Map", "Repositories"]);
    expect(labels(paletteEntries(input("member", knowledgeBase)))).toEqual(["New note", "Overview", "Documents", "Retrieval", "Evidence", "Review queue", "Health", "Memory", "Tasks", "Map", "Repositories"]);
  });

  it("opens a workspace from the palette on its landing section", () => {
    const entry = paletteEntries(input("owner")).find((candidate) => candidate.group === "Workspaces");
    expect(entry?.action).toEqual({ kind: "navigate", to: "/spaces/w1" });
  });
});

function workspace(role: SharedWorkspace["role"]): SharedWorkspace {
  return { workspace: { id: "w1", name: "Ops", created_at: "", updated_at: "", settings: {} }, organization_id: "o1", role };
}

function templateView(sections: WorkspaceTemplateView["sections"], labels: WorkspaceTemplateView["labels"] = { sections: {}, artifact_types: {} }): WorkspaceTemplateView {
  return {
    template: { id: "knowledge-base", version: 1, name: "Knowledge base", summary: "", icon: "book", custom: false },
    source: "workspace", reason: null, chosen_id: "knowledge-base", overrides: null, sections, labels, overview: { cards: ["index_coverage"], headline: null }, evidence: { default_view: "grid", types_first: [] }, assistant: { order: [], suggestions: [], phrases: [], focus: null }, retrieval: { type_chips: [] }, ranking: { verified: 1.1, boosts: [], recency: null }, health: { detectors: ["index_failed"], stale_after_days: null }, review: { order: [] }, map: { coverage_first: [], relations_first: [] }, repositories: { include: [], exclude: [] },
  };
}

const operationsNames = { sections: { tasks: "Actions", memory: "Lessons" }, artifact_types: { pr: "Pull request", api_spec: "API spec" } };

describe("the names a template gives", () => {
  it("rename a kind of evidence wherever it is named, and leave the others as they were", () => {
    expect(artifactTypeLabel("pr")).toBe("Pr");
    expect(artifactTypeLabel("pr", operationsNames.artifact_types)).toBe("Pull request");
    expect(artifactTypeLabel("api_spec", operationsNames.artifact_types)).toBe("API spec");
    expect(artifactTypeLabel("runbook", operationsNames.artifact_types)).toBe("Runbook");
    expect(artifactTypeLabel("pr", null)).toBe("Pr");
    // The tag of a file is its language when it has one; otherwise the (renamed) kind, and a note and a repository keep their own tags unless renamed.
    expect(artifactKindLabel({ artifact_type: "pr", language: null }, operationsNames.artifact_types)).toBe("Pull request");
    expect(artifactKindLabel({ artifact_type: "pr", language: "Markdown" }, operationsNames.artifact_types)).toBe("Markdown");
    expect(artifactKindLabel({ artifact_type: "note", language: null })).toBe("Note");
    expect(artifactKindLabel({ artifact_type: "note", language: null }, { note: "Field note" })).toBe("Field note");
    expect(artifactKindLabel({ artifact_type: "repository", language: null })).toBe("Git repository");
  });

  it("are in the title of the page and what a screen reader hears after a move", () => {
    const route = { name: "workspace", workspaceId: "w1", section: "tasks" } as const;
    expect(pageTitle(route, { workspace: "Ops" })).toBe("Ops · Tasks");
    expect(pageTitle(route, { workspace: "Ops", sectionLabels: operationsNames.sections })).toBe("Ops · Actions");
    expect(pageTitle({ ...route, section: "people" }, { workspace: "Ops", sectionLabels: operationsNames.sections })).toBe("Ops · People & activity");
  });

  it("are how the command palette lists a section and what it matches", () => {
    const base = { workspaces: [workspace("owner")], assistantWorkspace: undefined, currentWorkspace: workspace("owner"), files: [], cards: [], canAdministerSystem: false };
    const named = paletteEntries({ ...base, query: "", labels: operationsNames.sections }).filter((entry) => entry.group === "This workspace").map((entry) => entry.label);
    expect(named).toContain("Actions");
    expect(named).toContain("Lessons");
    expect(named).not.toContain("Tasks");
    expect(paletteEntries({ ...base, query: "actions", labels: operationsNames.sections }).some((entry) => entry.id === "section:tasks")).toBe(true);
    expect(paletteEntries({ ...base, query: "tasks", labels: operationsNames.sections }).some((entry) => entry.id === "section:tasks")).toBe(false);
  });

  it("show on the tabs, with the usual name kept as the tooltip", () => {
    vi.mocked(useTemplate).mockReturnValue([templateView(knowledgeBase, operationsNames), vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    const renamed = screen.getByRole("button", { name: /Actions/ });
    expect(renamed.getAttribute("title")).toBe("Tasks");
    expect(screen.getByRole("button", { name: /Lessons/ }).getAttribute("title")).toBe("Memory");
    expect(screen.queryByRole("button", { name: /^Tasks$/ })).toBeNull();
    // A tab that keeps its name has no tooltip.
    expect(screen.getByRole("button", { name: /Retrieval/ }).getAttribute("title")).toBeNull();
  });
});

describe("the workspace tabs", () => {
  const tabNames = () => screen.getAllByRole("button").map((button) => button.textContent?.replace("Admin", "").trim()).filter(Boolean);

  it("shows the high-use sections first while the workspace has no template", () => {
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    expect(tabNames()).toEqual(["Overview", "Retrieval", "Evidence", "Review", "More"]);
  });

  it("follow the template and end with a More menu for what it keeps out of the row", () => {
    vi.mocked(useTemplate).mockReturnValue([templateView(knowledgeBase), vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    expect(tabNames()).toEqual(["Overview", "Documents", "Retrieval", "Evidence", "Review", "Health", "Memory", "Tasks", "More"]);
  });

  it("show the open section even when it is under More, and ask the server for the template of their own workspace only with a token", () => {
    vi.mocked(useTemplate).mockReturnValue([templateView(knowledgeBase), vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="map" onNavigate={vi.fn()} workspace={workspace("member")} />);
    expect(tabNames()).toEqual(["Overview", "Documents", "Retrieval", "Evidence", "Review", "Health", "Memory", "Tasks", "Map", "More"]);
    expect(useTemplate).toHaveBeenCalledWith("t", "w1", true);
    cleanup();
    render(<WorkspaceTopbar workspace={workspace("member")} />);
    expect(useTemplate).toHaveBeenLastCalledWith("", "w1", false);
  });

  it("pins Settings to the end of the row as an icon, for administrators only, and never puts it under More", () => {
    vi.mocked(useTemplate).mockReturnValue([templateView({ primary: ["overview"], more: ["settings", "map"], landing: "overview" }), vi.fn(), {} as never]);
    const onNavigate = vi.fn();
    render(<WorkspaceTopbar accessToken="t" activeSection="settings" onNavigate={onNavigate} workspace={workspace("owner")} />);
    const settings = screen.getByRole("button", { name: "Settings" });
    expect(settings.textContent).toBe("");
    expect(settings.getAttribute("aria-current")).toBe("page");
    expect(screen.getAllByRole("button").slice(-2)).toEqual([screen.getByRole("button", { name: "People & activity" }), settings]);
    expect(screen.getAllByRole("button", { name: "Settings" })).toHaveLength(1);
    fireEvent.click(settings);
    expect(onNavigate).toHaveBeenCalledWith("settings");
    cleanup();
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("member")} />);
    expect(screen.queryByRole("button", { name: "Settings" })).toBeNull();
  });

  it("shows how many items wait on the Review tab, and nothing when none do", () => {
    const waiting = (count: number) => ({ items: Array.from({ length: count }, (_, index) => ({ kind: "evidence", id: `a${index}` })), evidence_count: count, memory_card_count: 0, finding_count: 0, snoozed: [] }) as never;
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    vi.mocked(useReviewQueue).mockReturnValue([waiting(3), vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    expect(screen.getByRole("button", { name: /^Review/ }).textContent).toContain("3");
    expect(screen.getByRole("button", { name: /^Review/ }).textContent).toContain("3 waiting");
    expect(useReviewQueue).toHaveBeenCalledWith("t", "w1", true);
    cleanup();
    vi.mocked(useReviewQueue).mockReturnValue([waiting(0), vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    expect(screen.queryByText("waiting")).toBeNull();
    cleanup();
    render(<WorkspaceTopbar workspace={workspace("owner")} />);
    expect(useReviewQueue).toHaveBeenLastCalledWith("", "w1", false);
  });
});

describe("the workspace row in groups", () => {
  it("shows the five groups and the pinned sections, and opens a group on its first section", () => {
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    const onNavigate = vi.fn();
    render(<WorkspaceTopbar accessToken="t" activeSection="map" onNavigate={onNavigate} workspace={workspace("owner")} />);
    for (const name of ["Overview", "Files", "Knowledge", "Work", "Insights"]) expect(screen.getByRole("button", { name })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Knowledge" }).getAttribute("aria-current")).toBe("page");
    expect(screen.getByRole("button", { name: "Settings" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Files" }));
    expect(onNavigate).toHaveBeenCalledWith("evidence");
    fireEvent.click(screen.getByRole("button", { name: "Knowledge" }));
    expect(onNavigate).toHaveBeenCalledTimes(1);
  });

  it("keeps the administrators' sections from a member", () => {
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("member")} />);
    expect(screen.queryByRole("button", { name: "Settings" })).toBeNull();
  });
});

describe("a group's sections under its tab", () => {
  it("shows the open group's sections with the review count on Knowledge and on Review", () => {
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    vi.mocked(useReviewQueue).mockReturnValue([{ items: [{}, {}] } as never, vi.fn(), {} as never]);
    const onNavigate = vi.fn();
    render(<WorkspaceTopbar accessToken="t" activeSection="map" onNavigate={onNavigate} workspace={workspace("owner")} />);
    const row = screen.getByRole("navigation", { name: "Knowledge sections" });
    expect(row.textContent).toContain("Memory");
    expect(row.textContent).toContain("Decisions");
    expect(screen.getByRole("button", { name: /^Review/ }).textContent).toContain("2");
    expect(screen.getByRole("button", { name: /^Knowledge/ }).textContent).toContain("2");
    fireEvent.click(screen.getByRole("button", { name: /^Decisions/ }));
    expect(onNavigate).toHaveBeenCalledWith("decisions");
  });

  it("folds the second row away instead of removing it when the group has no sections of its own to show", () => {
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    const { rerender } = render(<WorkspaceTopbar accessToken="t" activeSection="map" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    rerender(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    expect(screen.getByRole("navigation", { name: "Knowledge sections", hidden: true }).closest(".shared-workspace-sub")?.getAttribute("data-open")).toBe("false");
  });

  it("draws no second row for a group of one section", () => {
    vi.mocked(useTemplate).mockReturnValue([null, vi.fn(), {} as never]);
    render(<WorkspaceTopbar accessToken="t" activeSection="overview" onNavigate={vi.fn()} workspace={workspace("owner")} />);
    expect(screen.queryByRole("navigation", { name: "Overview sections" })).toBeNull();
  });
});

describe("templates and the groups", () => {
  it("orders a group's sections and names them as the template does, and puts a group it keeps under More behind More", () => {
    const sections = { primary: ["overview", "repositories", "evidence", "documents", "memory", "review", "decisions", "tasks", "projects", "people", "settings"], more: ["map", "health", "retrieval"], landing: "overview" };
    vi.mocked(useTemplate).mockReturnValue([templateView(sections, { sections: { evidence: "Sources" }, artifact_types: {} }), vi.fn(), {} as never]);
    const onNavigate = vi.fn();
    render(<WorkspaceTopbar accessToken="t" activeSection="evidence" onNavigate={onNavigate} workspace={workspace("owner")} />);
    const row = screen.getByRole("navigation", { name: "Files sections" });
    expect([...row.querySelectorAll("[data-tab-key]")].map((tab) => tab.textContent)).toEqual(["Repositories", "Sources", "Documents"]);
    expect(screen.queryByRole("button", { name: "Insights" })).toBeNull();
    expect(screen.getByRole("button", { name: "Knowledge" })).toBeTruthy();
  });
});

describe("a rail for many workspaces", () => {
  const navigation = { activeOrganizationId: null, isCreatingOrganization: false, selectOrganization: vi.fn(), startCreatingOrganization: vi.fn(), cancelOrganizationCreation: vi.fn() };
  const organizations = ["Acme", "Beta", "Core", "Delta"].map((name, index) => ({ id: `o${index}`, name }) as Organization);
  const many = Array.from({ length: 40 }, (_, index) => ({ workspace: { id: `w${index}`, name: index === 27 ? "Payroll" : `Space ${index}`, created_at: "", updated_at: "", settings: {} }, organization_id: `o${index % 4}`, role: "member" }) as SharedWorkspace);

  it("lists workspaces flat with their organization, finds one by a few letters and keeps one organization", () => {
    render(<OrganizationNavigationContext.Provider value={navigation}><OrganizationRail organizations={organizations} workspaceId="w0" workspaces={many} /></OrganizationNavigationContext.Provider>);
    expect(screen.queryByRole("button", { name: /^Acme$/ })).toBeNull();
    fireEvent.change(screen.getByRole("textbox", { name: "Filter workspaces" }), { target: { value: "pay" } });
    expect(screen.getByRole("button", { name: /Payroll/ })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Space 1$/ })).toBeNull();
    fireEvent.keyDown(screen.getByRole("button", { name: "Filter and sort workspaces" }), { key: "Enter" });
    fireEvent.click(screen.getByRole("menuitem", { name: "Reset filters" }));
    expect((screen.getByRole("textbox", { name: "Filter workspaces" }) as HTMLInputElement).value).toBe("");
    expect(screen.getByRole("button", { name: /Space 1$/ })).toBeTruthy();
  });
});
