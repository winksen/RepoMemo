import { act, cleanup, fireEvent, render, renderHook, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

vi.mock("../components/ui/toast", () => ({ Toast: () => null, showToast: vi.fn() }));

import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Checkbox } from "../components/ui/checkbox";
import { Combobox } from "../components/ui/combobox";
import { ConfirmProvider, useConfirm } from "../components/ui/confirm-dialog";
import { CopyButton } from "../components/ui/copy-button";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { DetailLayout } from "../components/ui/detail-layout";
import { Disclosure } from "../components/ui/disclosure";
import { forgetAccount, keepForAccount } from "../lib/accountStorage";
import { Field } from "../components/ui/field";
import { FilterChips, FilterMenu } from "../components/ui/filter-menu";
import { Input } from "../components/ui/input";
import { LoadingState } from "../components/ui/loading-state";
import { SearchField } from "../components/ui/search-field";
import { SegmentedControl } from "../components/ui/segmented-control";
import { Switch } from "../components/ui/switch";
import { showToast } from "../components/ui/toast";
import { useFormState } from "../lib/useFormState";
import { PageHeader } from "../components/ui/page-header";
import { setBreadcrumbsShown } from "../lib/breadcrumbSetting";
import { PropertyList } from "../components/ui/property-list";
import { SaveBar } from "../components/ui/save-bar";
import { SkeletonChart, SkeletonTiles } from "../components/ui/skeleton";
import { currentSectionKey, DataTable, FilterTiles, SectionedSettings, type DataColumn, SettingsPanel } from "../components/blocks";
import { DonutCard, FigureTiles, TrendCard, type DonutRow } from "../components/blocks";
import { FilesIcon as Files } from "@phosphor-icons/react";

// Radix measures and scrolls; jsdom has neither.
beforeAll(() => {
  Object.assign(window.HTMLElement.prototype, {
    hasPointerCapture: () => false,
    releasePointerCapture: () => undefined,
    scrollIntoView: () => undefined,
    setPointerCapture: () => undefined,
  });
  window.ResizeObserver = window.ResizeObserver ?? class { disconnect() { /* none */ } observe() { /* none */ } unobserve() { /* none */ } };
});

afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe("Field", () => {
  it("ties the label, the hint and the message to the control", () => {
    render(<Field hint="Letters only" invalid label="Name" message="Enter a name." required><Input /></Field>);
    const control = screen.getByLabelText("Name");
    expect(control.getAttribute("aria-invalid")).toBe("true");
    expect((control as HTMLInputElement).required).toBe(true);
    const described = control.getAttribute("aria-describedby") ?? "";
    expect(described.split(" ")).toHaveLength(2);
    expect(screen.getByText("Letters only").id).toBe(described.split(" ")[0]);
    expect(screen.getByText("Enter a name.").id).toBe(described.split(" ")[1]);
  });

  it("shows no message while the field is valid", () => {
    render(<Field label="Name" message="Enter a name."><Input /></Field>);
    expect(screen.queryByText("Enter a name.")).toBeNull();
    expect(screen.getByLabelText("Name").getAttribute("aria-invalid")).toBeNull();
  });
});

describe("Checkbox and Switch", () => {
  it("toggle from their label and report the new state", () => {
    const onCheck = vi.fn();
    const onSwitch = vi.fn();
    render(<><Checkbox checked={false} label="Remember me" onCheckedChange={onCheck} /><Switch checked={false} label="Email me" onCheckedChange={onSwitch} /></>);
    fireEvent.click(screen.getByText("Remember me"));
    expect(onCheck).toHaveBeenCalledWith(true);
    fireEvent.click(screen.getByText("Email me"));
    expect(onSwitch).toHaveBeenCalledWith(true);
    expect(screen.getByRole("switch").getAttribute("aria-checked")).toBe("false");
    expect(screen.getByRole("checkbox").getAttribute("aria-checked")).toBe("false");
  });

  it("do nothing while disabled", () => {
    const onSwitch = vi.fn();
    render(<Switch aria-label="Notifications" checked disabled onCheckedChange={onSwitch} />);
    fireEvent.click(screen.getByRole("switch", { name: "Notifications" }));
    expect(onSwitch).not.toHaveBeenCalled();
  });
});

describe("Dropdown", () => {
  it("opens its list in a portal and chooses with the keyboard", async () => {
    const onValueChange = vi.fn();
    const { container } = render(<Dropdown aria-label="Level" onValueChange={onValueChange} options={[{ label: "Info", value: "info" }, { label: "Warn", value: "warn" }]} value="info" />);
    const trigger = screen.getByRole("combobox", { name: "Level" });
    trigger.focus();
    fireEvent.keyDown(trigger, { key: "ArrowDown" });
    const option = await screen.findByRole("option", { name: "Warn" });
    expect(container.contains(option)).toBe(false);
    fireEvent.keyDown(option, { key: "Enter" });
    await waitFor(() => expect(onValueChange).toHaveBeenCalledWith("warn"));
  });
});

describe("ConfirmDialog and useConfirm", () => {
  function Ask({ onAnswer }: { onAnswer: (answer: boolean) => void }) {
    const confirm = useConfirm();
    return <Button onClick={() => void confirm({ action: "Delete", danger: true, title: "Delete it?" }).then(onAnswer)}>Ask</Button>;
  }

  it("resolves true on the decisive action and false on Cancel", async () => {
    const onAnswer = vi.fn();
    render(<ConfirmProvider><Ask onAnswer={onAnswer} /></ConfirmProvider>);
    fireEvent.click(screen.getByRole("button", { name: "Ask" }));
    expect(await screen.findByText("Delete it?")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Delete" }).className).toContain("rm-button-danger");
    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    await waitFor(() => expect(onAnswer).toHaveBeenLastCalledWith(true));
    fireEvent.click(screen.getByRole("button", { name: "Ask" }));
    fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(onAnswer).toHaveBeenLastCalledWith(false));
  });

  it("is not available outside its provider", () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(() => renderHook(() => useConfirm())).toThrow();
  });
});

describe("LoadingState, EmptyState and Badge", () => {
  it("say what is loading as a status line", () => {
    render(<LoadingState label="Loading jobs" />);
    expect(screen.getByRole("status").textContent).toBe("Loading jobs…");
  });

  it("show a title, a sentence and one action", () => {
    render(<EmptyState action={<Button>Create one</Button>} description="Nothing here yet." title="No jobs" />);
    expect(screen.getByText("No jobs")).toBeTruthy();
    expect(screen.getByText("Nothing here yet.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Create one" })).toBeTruthy();
  });

  it("marks a tone with data and leaves neutral plain", () => {
    render(<><Badge>Plain</Badge><Badge tone="warning">Review</Badge></>);
    expect(screen.getByText("Plain").getAttribute("data-tone")).toBeNull();
    expect(screen.getByText("Review").getAttribute("data-tone")).toBe("warning");
  });
});

describe("SegmentedControl", () => {
  const options = [{ label: "Grid", value: "grid" }, { label: "List", value: "list" }];

  it("chooses another option and never turns the chosen one off", () => {
    const onValueChange = vi.fn();
    render(<SegmentedControl aria-label="View" onValueChange={onValueChange} options={options} value="grid" />);
    fireEvent.click(screen.getByRole("radio", { name: "List" }));
    expect(onValueChange).toHaveBeenCalledWith("list");
    onValueChange.mockClear();
    fireEvent.click(screen.getByRole("radio", { name: "Grid" }));
    expect(onValueChange).not.toHaveBeenCalled();
  });
});

describe("Combobox", () => {
  const options = [
    { label: "Runbook", value: "1", description: "docs/runbook.md" },
    { label: "Design notes", value: "2", description: "docs/design.md" },
    { label: "Changelog", value: "3" },
  ];

  function Picker({ onValueChange }: { onValueChange: (value: string) => void }) {
    const [value, setValue] = useState("");
    return <Combobox aria-label="File" onValueChange={(next) => { setValue(next); onValueChange(next); }} options={options} value={value} />;
  }

  it("filters by what is typed, in the label or the description", async () => {
    render(<Picker onValueChange={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "File" }));
    const search = await screen.findByRole("combobox", { name: "Search: File" });
    expect(screen.getAllByRole("option")).toHaveLength(3);
    fireEvent.change(search, { target: { value: "design" } });
    expect(screen.getAllByRole("option")).toHaveLength(1);
    expect(screen.getByRole("option").textContent).toContain("Design notes");
    fireEvent.change(search, { target: { value: "zzz" } });
    expect(screen.queryAllByRole("option")).toHaveLength(0);
    expect(screen.getByText("Nothing matches")).toBeTruthy();
  });

  it("chooses the active match with Enter", async () => {
    const onValueChange = vi.fn();
    render(<Picker onValueChange={onValueChange} />);
    fireEvent.click(screen.getByRole("button", { name: "File" }));
    const search = await screen.findByRole("combobox", { name: "Search: File" });
    fireEvent.change(search, { target: { value: "change" } });
    fireEvent.keyDown(search, { key: "Enter" });
    expect(onValueChange).toHaveBeenCalledWith("3");
  });

  it("asks the caller for the matches of what is typed, shows them as given and keeps the chosen label", async () => {
    const onSearch = vi.fn();
    function Searching() {
      const [value, setValue] = useState("");
      const [shown, setShown] = useState(options);
      return <Combobox aria-label="File" onSearch={(text) => { onSearch(text); setShown(text ? [{ label: "Old archive", value: "9" }] : options); }} onValueChange={setValue} options={shown} value={value} />;
    }
    render(<Searching />);
    fireEvent.click(screen.getByRole("button", { name: "File" }));
    const search = await screen.findByRole("combobox", { name: "Search: File" });
    await waitFor(() => expect(onSearch).toHaveBeenCalledWith(""));
    // The text is not matched against the options here: the caller's answer is what is listed.
    fireEvent.change(search, { target: { value: "archive" } });
    await waitFor(() => expect(onSearch).toHaveBeenCalledWith("archive"));
    await waitFor(() => expect(screen.getByRole("option").textContent).toContain("Old archive"));
    fireEvent.keyDown(search, { key: "Enter" });
    // Closed, the list goes back to the newest files, and the chosen one is still named.
    await waitFor(() => expect(screen.getByRole("button", { name: "File" }).textContent).toContain("Old archive"));
  });
});

describe("SearchField", () => {
  function Filter({ initial = "abc" }: { initial?: string }) {
    const [value, setValue] = useState(initial);
    return <SearchField aria-label="Filter" onValueChange={setValue} value={value} />;
  }

  it("clears with Escape and with its clear button", () => {
    render(<Filter />);
    const field = screen.getByLabelText("Filter") as HTMLInputElement;
    fireEvent.keyDown(field, { key: "Escape" });
    expect(field.value).toBe("");
    expect(screen.queryByRole("button", { name: "Clear search" })).toBeNull();
    fireEvent.change(field, { target: { value: "xyz" } });
    fireEvent.click(screen.getByRole("button", { name: "Clear search" }));
    expect(field.value).toBe("");
    expect(document.activeElement).toBe(field);
  });

  it("lets Escape through when there is nothing to clear", () => {
    const onKeyDown = vi.fn();
    render(<div onKeyDown={onKeyDown}><SearchField aria-label="Filter" onValueChange={() => undefined} value="" /></div>);
    fireEvent.keyDown(screen.getByLabelText("Filter"), { key: "Escape" });
    expect(onKeyDown).toHaveBeenCalled();
  });
});

describe("CopyButton", () => {
  it("copies, says Copied for two seconds and then goes back", async () => {
    vi.useFakeTimers();
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
    render(<CopyButton label="Copy hash" text="Copy" value="abc123" />);
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: /Copy/ })); });
    expect(writeText).toHaveBeenCalledWith("abc123");
    expect(screen.getByRole("button", { name: /Copied/ })).toBeTruthy();
    await act(async () => { vi.advanceTimersByTime(2100); });
    expect(screen.getByRole("button", { name: /Copy$/ })).toBeTruthy();
    vi.useRealTimers();
  });

  it("warns by toast and runs onUnavailable when the clipboard refuses", async () => {
    Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: vi.fn().mockRejectedValue(new Error("denied")) } });
    const onUnavailable = vi.fn();
    render(<CopyButton label="Copy hash" onUnavailable={onUnavailable} value="abc123" />);
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Copy hash" })); });
    expect(onUnavailable).toHaveBeenCalledTimes(1);
    expect(showToast).toHaveBeenCalledWith("warning", expect.stringContaining("Copy is not available"));
  });
});

describe("useFormState", () => {
  it("follows the saved record: a new initial value starts the form over", () => {
    const { result, rerender } = renderHook(({ name }) => useFormState({ name }), { initialProps: { name: "Ada" } });
    act(() => result.current.set("name", "Grace"));
    expect(result.current.isDirty).toBe(true);
    rerender({ name: "Grace" });
    expect(result.current.isDirty).toBe(false);
    expect(result.current.values.name).toBe("Grace");
  });
});

describe("FigureTiles", () => {
  it("shows a number, a string as it is, and a skeleton while a figure is unknown", () => {
    const { container } = render(<FigureTiles tiles={[{ icon: Files, label: "Evidence", value: 1234 }, { icon: Files, label: "Indexed", value: "80%" }, { icon: Files, label: "Memory", value: null }]} />);
    expect(screen.getByText("Evidence").nextElementSibling?.textContent).toBe((1234).toLocaleString());
    expect(screen.getByText("Indexed").nextElementSibling?.textContent).toBe("80%");
    expect(container.querySelector("dd .rm-skeleton, dd [aria-hidden]")).not.toBeNull();
  });
});

describe("DonutCard", () => {
  const rows: DonutRow[] = [{ id: "a", label: "Alpha", value: 3, color: "red" }, { id: "b", label: "Beta", value: 1, color: "blue" }];
  const metric = { label: "Files", unit: "files", empty: "No files", format: (value: number) => String(value) };
  it("lists each part and selects one on a click", () => {
    const onSelect = vi.fn();
    render(<DonutCard legendLabel="Parts" mark={() => null} metric={metric} onSelect={onSelect} rows={rows} selected={null} />);
    fireEvent.click(screen.getByRole("button", { name: /Alpha/ }));
    expect(onSelect).toHaveBeenCalledWith("a");
  });
  it("draws no ring when there is nothing to divide: it says what fills it", () => {
    const { container } = render(<DonutCard legendLabel="Parts" mark={() => null} metric={{ ...metric, emptyHint: "Files you add appear here." }} onSelect={vi.fn()} rows={[{ id: "a", label: "Alpha", value: 0, color: "red" }]} selected={null} />);
    expect(container.querySelector("svg")).toBeNull();
    expect(screen.getByText("No files")).toBeTruthy();
    expect(screen.getByText("Files you add appear here.")).toBeTruthy();
  });
});

describe("TrendCard", () => {
  const empty = { current: [0, 0, 0], previous: [0, 0, 0], days: ["2026-12-01", "2026-12-02", "2026-12-03"], currentTotal: 0, previousTotal: 0 };
  it("draws no bars when nothing happened in either period", () => {
    const { container } = render(<TrendCard emptyHint="Files you add appear here." emptyNote="No files stored in the last 6 days" metric={{ key: "count", label: "Files", caption: "files added", format: (value: number) => String(value) }} period={3} scope="All" series={empty} />);
    expect(container.querySelector("svg")).toBeNull();
    expect(screen.getByText("No files stored in the last 6 days")).toBeTruthy();
  });
});

describe("PageHeader", () => {
  it("puts controls before the actions and draws no scope before the title", () => {
    const { container } = render(<PageHeader actions={<button type="button">Act</button>} controls={<span>Menu</span>} title="Overview" />);
    const root = container.querySelector(".rm-page-header");
    expect(root?.querySelector("h1")?.textContent).toBe("Overview");
    const end = container.querySelector(".rm-page-header-actions");
    expect(end?.firstElementChild?.className).toBe("rm-page-header-controls");
    expect(end?.lastElementChild?.textContent).toBe("Act");
  });
});

describe("SettingsPanel", () => {
  it("draws the title, the line, the body and the footer, and marks the danger variant", () => {
    const { container } = render(<SettingsPanel description="One line." footer={<button type="button">Save</button>} title="Panel" variant="danger"><p>Body</p></SettingsPanel>);
    expect(screen.getByRole("heading", { name: "Panel" })).toBeTruthy();
    expect(screen.getByText("One line.")).toBeTruthy();
    expect(container.querySelector("section")?.classList.contains("is-danger")).toBe(true);
    expect(container.querySelector("footer")?.textContent).toBe("Save");
  });
});

describe("SectionedSettings", () => {
  it("opens the section the address names, and the first when it names none", () => {
    expect(currentSectionKey(["a", "b"], "?section=b")).toBe("b");
    expect(currentSectionKey(["a", "b"], "?section=zz")).toBe("a");
    expect(currentSectionKey(["a", "b"], "")).toBe("a");
  });
  it("opens a subsection by its key, and an old key opens the first section of its group", () => {
    const keys = ["general.look", "connections.repositories", "connections.webhooks"];
    expect(currentSectionKey(keys, "?section=connections.webhooks")).toBe("connections.webhooks");
    expect(currentSectionKey(keys, "?section=connections")).toBe("connections.repositories");
  });
  it("opens the flat section an old grouped key names, and writes it into the address", () => {
    window.history.replaceState(null, "", "/system/settings");
    render(<SectionedSettings label="Named" named sections={[{ key: "general", label: "General", content: <p>G</p> }, { key: "webhooks", label: "Webhooks", content: <p>W</p> }]} />);
    expect(window.location.pathname).toBe("/system/settings/general");
    expect(currentSectionKey(["general", "webhooks"], "?section=connections.webhooks")).toBe("webhooks");
    window.history.replaceState(null, "", "/");
  });
  it("parts the groups with a line, without a heading", () => {
    render(<SectionedSettings label="Grouped" sections={[{ key: "a", group: "one", label: "Look", content: <p>L</p> }, { key: "b", group: "two", label: "Repositories", content: <p>R</p> }, { key: "c", group: "two", label: "Webhooks", content: <p>W</p> }]} />);
    expect(screen.getAllByRole("separator")).toHaveLength(1);
    expect(screen.queryByText("two")).toBeNull();
  });
  it("shows one section at a time and puts the key in the address", () => {
    render(<SectionedSettings label="Sections" sections={[{ key: "a", label: "First", content: <p>One</p> }, { key: "b", label: "Second", content: <p>Two</p> }]} />);
    expect(screen.getByText("One")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Second" }));
    expect(window.location.search).toBe("?section=b");
  });
});

describe("Skeleton blocks", () => {
  it("announce what loads once, and hide the placeholders", () => {
    render(<><SkeletonTiles label="Loading figures" /><SkeletonChart label="Loading the chart" /></>);
    expect(screen.getAllByRole("status").map((node) => node.textContent)).toEqual(["Loading figures…", "Loading the chart…"]);
  });
});

describe("DataTable", () => {
  const rows = [{ id: "1", name: "Beta" }, { id: "2", name: "Alpha" }];
  type Person = { id: string; name: string };
  const columns: DataColumn<Person>[] = [{ key: "name", header: "Name", rowHeader: true, render: (row) => row.name, compare: (left, right) => left.name.localeCompare(right.name) }];
  it("sorts a sortable column ascending then descending", () => {
    render(<DataTable<Person> columns={columns} empty={{ title: "None" }} rowKey={(row) => row.id} rows={rows} />);
    const names = () => screen.getAllByRole("rowheader").map((cell) => cell.textContent);
    expect(names()).toEqual(["Beta", "Alpha"]);
    fireEvent.click(screen.getByRole("button", { name: "Name" }));
    expect(names()).toEqual(["Alpha", "Beta"]);
    fireEvent.click(screen.getByRole("button", { name: "Name" }));
    expect(names()).toEqual(["Beta", "Alpha"]);
  });
  it("shows the empty state in place of the rows, and an actions column when asked", () => {
    const { rerender } = render(<DataTable<Person> columns={columns} empty={{ title: "None" }} rowKey={(row) => row.id} rows={[]} />);
    expect(screen.getByText("None")).toBeTruthy();
    rerender(<DataTable<Person> actions={() => [{ label: "Open", onSelect: () => undefined }]} actionsLabel={(row) => `Actions for ${row.name}`} columns={columns} empty={{ title: "None" }} rowKey={(row) => row.id} rows={rows} />);
    expect(screen.getByRole("button", { name: "Actions for Beta" })).toBeTruthy();
  });
});

describe("FilterTiles", () => {
  it("marks the pressed tile and reports the one chosen", () => {
    const onSelect = vi.fn();
    render(<FilterTiles label="Filter" onSelect={onSelect} selected="all" tiles={[{ key: "all", label: "Waiting", value: 3 }, { key: "files", label: "Files", value: 2 }]} />);
    expect(screen.getByRole("button", { name: /Waiting/ }).getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole("button", { name: /Files/ }).getAttribute("aria-pressed")).toBe("false");
    fireEvent.click(screen.getByRole("button", { name: /Files/ }));
    expect(onSelect).toHaveBeenCalledWith("files");
  });
});

describe("FilterMenu and FilterChips", () => {
  it("counts the filters that are on, removes one by its chip and clears all", () => {
    const remove = vi.fn();
    const clear = vi.fn();
    const active = [{ key: "priority", label: "Priority: high", onRemove: remove }, { key: "label", label: "Label: bug", onRemove: vi.fn() }];
    render(<><FilterMenu active={active}><span>Fields</span></FilterMenu><FilterChips active={active} onClearAll={clear} /></>);
    expect(screen.getByRole("button", { name: "Filters, 2 on" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Remove filter Priority: high" }));
    expect(remove).toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Clear all" }));
    expect(clear).toHaveBeenCalled();
  });

  it("shows no chips while no filter is on", () => {
    const { container } = render(<FilterChips active={[]} onClearAll={vi.fn()} />);
    expect(container.textContent).toBe("");
  });
});

describe("DetailLayout", () => {
  it("draws the header, the content and the properties column after it in reading order", () => {
    const { container } = render(<DetailLayout aside={<p>State: open</p>} header={<PageHeader title="Task" />}><p>Description</p></DetailLayout>);
    expect(screen.getByRole("heading", { level: 1, name: "Task" })).toBeTruthy();
    const aside = screen.getByRole("complementary", { name: "Properties" });
    expect(aside.textContent).toBe("State: open");
    expect(container.querySelector(".rm-detail-layout-body")?.className).toContain("has-aside");
    expect(container.querySelector(".rm-detail-layout-main")?.nextElementSibling).toBe(aside);
  });

  it("is one column without properties", () => {
    const { container } = render(<DetailLayout><p>Body</p></DetailLayout>);
    expect(screen.queryByRole("complementary")).toBeNull();
    expect(container.querySelector(".rm-detail-layout-body")?.className).not.toContain("has-aside");
  });
});

describe("PropertyList", () => {
  it("shows plain values and names a value that opens a menu", () => {
    render(<PropertyList items={[
      { label: "Path", value: "docs/a.md" },
      { label: "Priority", onChange: vi.fn(), options: [{ label: "High", value: "high" }, { label: "Low", value: "low" }], selected: "high" },
    ]} />);
    expect(screen.getByText("docs/a.md")).toBeTruthy();
    const trigger = screen.getByRole("button", { name: "Priority: High. Change" });
    expect(trigger.getAttribute("aria-haspopup")).toBe("menu");
  });

  it("shows the chosen label without a menu when it cannot change", () => {
    render(<PropertyList items={[{ disabled: true, label: "Priority", onChange: vi.fn(), options: [{ label: "High", value: "high" }], selected: "high" }]} />);
    expect(screen.queryByRole("button")).toBeNull();
    expect(screen.getByText("High")).toBeTruthy();
  });
});

describe("Disclosure", () => {
  it("is closed at first and still open after a reload once opened", () => {
    keepForAccount("disclosure-test");
    const first = render(<Disclosure id="test.advanced" title="Advanced"><p>Hidden part</p></Disclosure>);
    const toggle = screen.getByRole("button", { name: "Advanced" });
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    first.unmount();
    render(<Disclosure id="test.advanced" title="Advanced"><p>Hidden part</p></Disclosure>);
    expect(screen.getByRole("button", { name: "Advanced" }).getAttribute("aria-expanded")).toBe("true");
    forgetAccount();
  });
});

describe("SaveBar", () => {
  it("shows nothing without changes, then the count, Discard and Save", () => {
    const discard = vi.fn();
    const save = vi.fn();
    const { rerender } = render(<ConfirmProvider><SaveBar changes={0} onDiscard={discard} onSave={save} /></ConfirmProvider>);
    expect(screen.queryByRole("region", { name: "Unsaved changes" })).toBeNull();
    rerender(<ConfirmProvider><SaveBar changes={2} onDiscard={discard} onSave={save} /></ConfirmProvider>);
    expect(screen.getByText("2 unsaved changes")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Discard" }));
    expect(discard).toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));
    expect(save).toHaveBeenCalled();
  });
});

describe("PageHeader breadcrumb", () => {
  it("draws nothing until breadcrumbs are turned on", () => {
    render(<PageHeader breadcrumb={[{ label: "T-12" }]} title="Fix the build" />);
    expect(screen.queryByRole("navigation", { name: "Breadcrumb" })).toBeNull();
  });
  it("opens each crumb's page and marks the last one as the current page", () => {
    setBreadcrumbsShown(true);
    const open = vi.fn();
    render(<PageHeader breadcrumb={[{ href: "/orgs/o1", label: "Acme", onClick: open }, { href: "/spaces/w1", label: "Ops", onClick: vi.fn() }, { label: "T-12" }]} title="Fix the build" />);
    const trail = screen.getByRole("navigation", { name: "Breadcrumb" });
    expect(trail.textContent).toBe("AcmeOpsT-12");
    fireEvent.click(screen.getByRole("link", { name: "Acme" }));
    expect(open).toHaveBeenCalled();
    expect(screen.getByText("T-12").closest("[aria-current]")?.getAttribute("aria-current")).toBe("page");
  });
});
