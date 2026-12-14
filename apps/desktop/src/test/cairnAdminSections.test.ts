import { describe, expect, it } from "vitest";
import { allowedSections } from "../web/cairn-admin/CairnAdminPanel";
import type { CairnAdminView } from "../types";

const view = (sections: string[]) => ({ sections }) as CairnAdminView;

describe("the CAIRN administration in task order", () => {
  it("gives routines a tab of their own and joins usage and history as Activity", () => {
    expect(allowedSections(view(["overview", "memory", "setup", "usage", "history"]))).toEqual(["overview", "memory", "routines", "setup", "activity"]);
  });

  it("puts Setup first until every workspace has its brief", () => {
    expect(allowedSections(view(["overview", "models", "setup"]), true)).toEqual(["setup", "overview", "models"]);
    expect(allowedSections(view(["overview", "models"]), true)).toEqual(["overview", "models"]);
  });
});
