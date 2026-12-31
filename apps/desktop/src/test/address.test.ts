import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { fullId, internalAddress, longId, publicAddress, setKnownPlaces } from "../web/address";

const org = "0b9c7f2e-4d1a-4c3b-9f10-2a6d8e5b7c41";
const space = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
const file = "00000000-0000-4000-8000-000000000001";
const o = longId(org).slice(-10);
const s = longId(space).slice(-10);

describe("public addresses", () => {
  beforeEach(() => setKnownPlaces([org], [{ id: space, organizationId: org }]));
  afterEach(() => setKnownPlaces([], []));

  it("writes an id in 22 characters that read back", () => {
    for (const id of [org, space, file, "ffffffff-ffff-4fff-bfff-ffffffffffff"]) {
      expect(longId(id)).toHaveLength(22);
      expect(fullId(longId(id))).toBe(id);
    }
  });

  it.each([
    [`/spaces/${space}`, `/orgs/${o}/spaces/${s}`],
    [`/spaces/${space}/overview`, `/orgs/${o}/spaces/${s}/overview`],
    [`/spaces/${space}/map`, `/orgs/${o}/spaces/${s}/knowledge/map`],
    [`/spaces/${space}/artifacts/${file}?line=4`, `/orgs/${o}/spaces/${s}/files/evidence/${longId(file)}?line=4`],
    [`/spaces/${space}/memory-cards/${file}`, `/orgs/${o}/spaces/${s}/knowledge/memory/${longId(file)}`],
    [`/spaces/${space}/tasks/T-12`, `/orgs/${o}/spaces/${s}/work/tasks/T-12`],
    [`/spaces/${space}/settings?section=ai.policy`, `/orgs/${o}/spaces/${s}/settings/ai/policy`],
    [`/orgs/${org}`, `/orgs/${o}`],
    [`/orgs/${org}/administration?section=members`, `/orgs/${o}/settings/members`],
    ["/system/overview", "/system/overview"],
    ["/system/users", "/system/users"],
    ["/system/jobs", "/system/settings/jobs"],
    ["/system/logs", "/system/logs"],
    ["/cairn/admin/activity", "/cairn/admin/activity"],
    ["/system/settings?section=mail", "/system/settings/mail"],
    ["/cairn/admin/models", "/cairn/admin/settings/models"],
    [`/cairn/${file}`, `/cairn/${longId(file)}`],
    ["/profile?section=notifications", "/profile/notifications"],
    ["/profile?section=security.two-step", "/profile/security/two-step"],
  ])("shows %s as %s and reads it back", (internal, shown) => {
    expect(publicAddress(internal)).toBe(shown);
    expect(publicAddress(shown)).toBe(shown);
    expect(internalAddress(shown)).toBe(internal);
  });

  it("leaves what it cannot translate as it was written", () => {
    setKnownPlaces([], []);
    expect(publicAddress(`/spaces/${space}/map`)).toBe(`/spaces/${space}/map`);
    expect(publicAddress("/dashboard")).toBe("/dashboard");
  });
});
