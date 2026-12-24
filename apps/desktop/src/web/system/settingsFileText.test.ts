import { describe, expect, it } from "vitest";
import type { SystemSetting } from "../../types";
import { settingChanges, settingsFile } from "./settingsFileText";

const setting = (key: string, value: boolean | number, source: SystemSetting["source"]): SystemSetting => ({
  key, value, source, group: "Limits", label: key, description: "", kind: typeof value === "number" ? "integer" : "boolean", min: 0, max: 10, unit: "", options: [],
  default_value: 0, overridden: source === "page", variable: null, variable_set: false, updated_at: null, updated_by: null,
});

describe("settings as a file", () => {
  it("brings what differs from the defaults to another server", () => {
    const file = settingsFile([setting("a", 5, "page"), setting("b", true, "environment"), setting("c", 1, "default"), setting("d", 2, "page")]);
    const { changes, unknown } = settingChanges(file, [setting("a", 3, "default"), setting("b", true, "default"), setting("c", 9, "page")]);
    expect(changes.map((change) => [change.setting.key, change.value])).toEqual([["a", 5]]);
    expect(unknown).toEqual(["d"]);
  });

  it("refuses another file and a value of another kind", () => {
    expect(() => settingChanges("{}", [])).toThrow();
    expect(() => settingChanges('{"format":"repomemo-settings","values":{"a":"x"}}', [setting("a", 3, "default")])).toThrow();
  });
});
