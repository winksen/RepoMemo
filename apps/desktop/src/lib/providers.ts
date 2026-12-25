import listed from "../../../../crates/ai/providers.json";
import type { CairnConnection } from "../types";

/** A provider RepoMemo knows by name. The list is the server's own file (V0.13.1): a provider is added there and nowhere else. */
export interface Provider {
  id: string;
  name: string;
  /** Who runs it, so who receives what CAIRN sends. */
  runs: string;
  kind: CairnConnection["kind"];
  base_url: string;
  place: "local" | "cloud";
  key_page?: string;
  key_help?: string;
  /** How its keys begin, where no other provider's do. */
  key_starts?: string[];
  docs: string;
  tools: boolean;
  pictures: boolean;
  embeddings: boolean;
}

export const PROVIDERS = listed as Provider[];

const hostOf = (address: string) => { try { return new URL(address).host; } catch { return ""; } };

/** The provider of a connection (V0.13.2): the address says it, so a connection made before the list says it too. */
export function providerAt(kind: string, baseUrl: string): Provider | undefined {
  if (kind !== "openai_compatible") return PROVIDERS.find((provider) => provider.kind === kind);
  const host = hostOf(baseUrl);
  return PROVIDERS.find((provider) => provider.kind === kind && hostOf(provider.base_url) === host);
}
