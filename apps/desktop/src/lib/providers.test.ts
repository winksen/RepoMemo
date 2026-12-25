import { describe, expect, it } from "vitest";
import { keyOfAnother, providerAt } from "./providers";

describe("a key of another provider", () => {
  const claude = providerAt("openai_compatible", "https://api.anthropic.com/v1");
  it("is named, and a key that could be anyone's is not", () => {
    expect(keyOfAnother("sk-proj-abc", claude)?.id).toBe("gpt");
    expect(keyOfAnother("sk-ant-abc", claude)).toBeUndefined();
    expect(keyOfAnother("sk-abc", claude)).toBeUndefined();
    expect(keyOfAnother("gsk_abc", undefined), "an address of one's own").toBeUndefined();
  });
});

describe("the provider of a connection", () => {
  it("is read from its address", () => {
    expect(providerAt("openai_compatible", "https://api.moonshot.ai/v1")?.id).toBe("kimi");
    expect(providerAt("openai_compatible", "https://api.moonshot.cn/v1")?.id).toBe("kimi-china");
    expect(providerAt("openrouter", "https://openrouter.ai/api/v1")?.id).toBe("openrouter");
    expect(providerAt("ollama", "http://192.168.1.4:11434")?.id).toBe("ollama");
    expect(providerAt("openai_compatible", "https://ai.example.com/v1")).toBeUndefined();
    expect(providerAt("openai_compatible", "not an address")).toBeUndefined();
  });
});
