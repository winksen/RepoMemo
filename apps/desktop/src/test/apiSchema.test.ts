import { describe, expect, it } from "vitest";
import type { ApiDescription } from "../lib/sharedApi";
import { fieldsOf, namedIn, typeText } from "../web/apiSchema";

const ref = (name: string) => ({ $ref: `#/components/schemas/${name}` });
const api: ApiDescription = { paths: {}, components: { schemas: {
  Task: { type: "object", properties: { id: { type: "string" }, parent: { anyOf: [ref("Task"), { type: "null" }] }, owner: ref("User") }, required: ["id"] },
  User: { allOf: [{ type: "object", properties: { name: { type: ["string", "null"], description: "As shown." } } }, ref("Role")] },
  Role: { type: "object", properties: { role: { type: "string", enum: ["owner", "member"] } } },
} } };

describe("the API reference reads a schema", () => {
  it("says a type in words", () => {
    expect(typeText({ type: "array", items: ref("Task") })).toBe("Task[]");
    expect(typeText({ anyOf: [ref("Task"), { type: "null" }] })).toBe("Task or null");
    expect(typeText({})).toBe("any");
  });
  it("lists each named type once, one that holds itself too", () => {
    expect(namedIn({ type: "array", items: ref("Task") }, api)).toEqual(["Task", "User", "Role"]);
  });
  it("gives the fields of what a type is made of", () => {
    expect(fieldsOf(ref("User"), api)).toEqual([
      { name: "name", type: "string or null", required: false, description: "As shown." },
      { name: "role", type: "\"owner\" | \"member\"", required: false, description: undefined },
    ]);
  });
});
