import { useEffect, useState } from "react";
import { currentSearch, navigate } from "./router";

/** Leads an old `?section=` link to where its screen went. Read while rendering: the side list rewrites an unknown section after that. */
export function useMovedSection(moved: RegExp, to: string) {
  const [asked] = useState(() => new URLSearchParams(currentSearch()).get("section") ?? "");
  useEffect(() => {
    if (moved.test(asked)) navigate(to, true);
  }, []);
}
