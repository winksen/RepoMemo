import { describe, expect, it } from "vitest";
import { zipEntries } from "../lib/unzip";

// jsdom's files cannot be streamed, a browser's can.
Blob.prototype.stream ??= function stream(this: Blob) {
  const read = this.arrayBuffer();
  return new ReadableStream({ async start(controller) { controller.enqueue(new Uint8Array(await read)); controller.close(); } });
};

/** `docs/crane.md`, and `../evil.txt`, which tries to leave its folder. */
const ARCHIVE = "UEsDBBQAAAAIAKW8mV28C47NDwAAAMgAAAANAAAAZG9jcy9jcmFuZS5tZFNWcM/PyUwsyVBQHtIsAFBLAwQUAAAACAClvJldgxbcjAMAAAABAAAACwAAAC4uL2V2aWwudHh0qwAAUEsBAhQAFAAAAAgApbyZXbwLjs0PAAAAyAAAAA0AAAAAAAAAAAAAAIABAAAAAGRvY3MvY3JhbmUubWRQSwECFAAUAAAACAClvJldgxbcjAMAAAABAAAACwAAAAAAAAAAAAAAgAE6AAAALi4vZXZpbC50eHRQSwUGAAAAAAIAAgB0AAAAZgAAAAAA";

describe("zipEntries", () => {
  it("gives the files of an archive in a folder of its name", async () => {
    const bytes = Uint8Array.from(atob(ARCHIVE), (letter) => letter.charCodeAt(0));
    const entries = await zipEntries(new File([bytes], "port.zip"));
    expect(entries.map((entry) => entry.webkitRelativePath)).toEqual(["port/docs/crane.md", "port/evil.txt"]);
    expect(await (await entries[0].open()).text()).toBe("# Goliath ".repeat(20));
  });

  it("says when a file is no archive", async () => {
    await expect(zipEntries(new File(["hello"], "not.zip"))).rejects.toThrow("not.zip is not a ZIP archive");
  });
});
