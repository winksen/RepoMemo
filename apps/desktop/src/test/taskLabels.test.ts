import { describe, expect, it } from "vitest";
import { LABEL_COLOR_NAMES, taskListParams } from "../lib/sharedApi";
import { colorLabel } from "../web/TaskLabels";

describe("task labels", () => {
  it("offers the nine colours the server accepts, each named for a menu", () => {
    expect(LABEL_COLOR_NAMES).toHaveLength(9);
    expect(LABEL_COLOR_NAMES[0]).toBe("gray");
    expect(colorLabel("purple")).toBe("Purple");
  });

  it("filters the task list by one label id, so a merged label's tasks are found under the label that stays", () => {
    const params = new URLSearchParams(taskListParams({ label: "l1", status: "open" }, { limit: 24, offset: 0 }));
    expect(params.get("label")).toBe("l1");
    expect(params.get("status")).toBe("open");
    expect(new URLSearchParams(taskListParams({ label: "" }, { limit: 24, offset: 0 })).has("label")).toBe(false);
  });
});
