import assert from "node:assert/strict";
import { test } from "node:test";
import { check, LIMIT, offenders, rowFor } from "./check-words.mjs";

const long = "x".repeat(LIMIT + 1);

test("a muted line over the limit is an offender, one at the limit is not", () => {
  assert.equal(offenders(`<p className="shared-muted-copy">${long}</p>`).length, 1);
  assert.equal(offenders(`<p className="shared-muted-copy">${"x".repeat(LIMIT)}</p>`).length, 0);
});

test("only the literal text is measured: an expression in braces is left out", () => {
  assert.equal(offenders(`<p className="rm-field-hint">Short {someVeryLongExpression.that.would.count.for.more.than.the.limit.if.it.were.measured.as.text.in.the.line}</p>`).length, 0);
});

test("a description or hint prop is measured, and a short one passes", () => {
  assert.equal(offenders(`<Field hint="${long}" />`).length, 1);
  assert.equal(offenders(`<Field description="Short." />`).length, 0);
});

test("banned words, a toast that ends with ! and a Sparkle import fail", () => {
  assert.equal(offenders(`showToast("success", "Successfully saved.");`).length >= 1, true);
  assert.equal(offenders(`const note = "a seamless way";`).length, 1);
  assert.equal(offenders(`showToast("success", "Saved!");`).length, 1);
  assert.equal(offenders(`import { Sparkle } from "@phosphor-icons/react";`).length, 1);
  assert.equal(offenders(`// a seamless comment\nconst fine = "Saved";`).length, 0);
});

test("an offender passes while it is owed, by line or by text when the line moved, and an owed entry that is gone fails", () => {
  const found = [{ file: "a.tsx", line: 5, text: "Too long", kind: "130 characters" }];
  assert.deepEqual(check(found, { owed: { "a.tsx:5": { row: "V0.11.152", text: "Too long" } } }), []);
  assert.deepEqual(check([{ ...found[0], line: 9 }], { owed: { "a.tsx:5": { row: "V0.11.152", text: "Too long" } } }), []);
  assert.equal(check(found, { owed: {} }).length, 1);
  assert.equal(check([], { owed: { "a.tsx:5": { row: "V0.11.152", text: "Too long" } } }).length, 1);
});

test("the row that fixes a file follows where it is", () => {
  assert.equal(rowFor("web/workspace/TasksSection.tsx"), "V0.11.152");
  assert.equal(rowFor("web/system/Users.tsx"), "V0.11.153");
  assert.equal(rowFor("web/Profile.tsx"), "V0.11.154");
});
