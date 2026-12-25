import { describe, expect, it } from "vitest";
import { providerAt } from "./providers";

describe("the provider of a connection", () => {
  it("is read from its address", () => {
    expect(providerAt("openai_compatible", "https://api.moonshot.ai/v1")?.id).toBe("kimi");
    expect(providerAt("openrouter", "https://openrouter.ai/api/v1")?.id).toBe("openrouter");
    expect(providerAt("ollama", "http://192.168.1.4:11434")?.id).toBe("ollama");
    expect(providerAt("openai_compatible", "https://ai.example.com/v1")).toBeUndefined();
    expect(providerAt("openai_compatible", "not an address")).toBeUndefined();
  });
});
