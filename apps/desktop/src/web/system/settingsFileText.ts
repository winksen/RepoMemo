import type { SystemSetting } from "../../types";

export interface SettingChange { setting: SystemSetting; value: boolean | number | string }

const FORMAT = "repomemo-settings";

/** The settings whose value is not RepoMemo's own default, by their key. */
export function settingsFile(settings: SystemSetting[]): string {
  const values = Object.fromEntries(settings.filter((setting) => setting.source !== "default").map((setting) => [setting.key, setting.value]));
  return `${JSON.stringify({ format: FORMAT, format_version: 1, values }, null, 2)}\n`;
}

/** What a file would change here, and the keys this server does not know. Throws when the file is something else. */
export function settingChanges(text: string, settings: SystemSetting[]): { changes: SettingChange[]; unknown: string[] } {
  const file: unknown = JSON.parse(text);
  if (typeof file !== "object" || file === null || !("format" in file) || file.format !== FORMAT || !("values" in file) || typeof file.values !== "object" || file.values === null) throw new Error("not a settings file");
  const changes: SettingChange[] = [];
  const unknown: string[] = [];
  for (const [key, value] of Object.entries(file.values)) {
    const setting = settings.find((entry) => entry.key === key);
    if (!setting) unknown.push(key);
    else if (typeof value !== typeof setting.value) throw new Error(`${key} has another kind of value`);
    else if (value !== setting.value) changes.push({ setting, value });
  }
  return { changes, unknown };
}
