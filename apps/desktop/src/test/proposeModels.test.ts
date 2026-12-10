import { describe, expect, it } from "vitest";
import { proposeModels } from "../lib/proposeModels";

describe("proposeModels", () => {
  it("takes one model to write with and one to search by", () => {
    expect(proposeModels(["nomic-embed-text:latest", "llama3.2:3b", "mxbai-embed-large"])).toEqual({ text: "llama3.2:3b", embedding: "nomic-embed-text:latest" });
    expect(proposeModels(["qwen2.5-7b-instruct", "bge-m3"])).toEqual({ text: "qwen2.5-7b-instruct", embedding: "bge-m3" });
  });

  it("proposes only what is there", () => {
    expect(proposeModels(["llama3.2:3b"])).toEqual({ text: "llama3.2:3b", embedding: null });
    expect(proposeModels([])).toEqual({ text: null, embedding: null });
  });
});
