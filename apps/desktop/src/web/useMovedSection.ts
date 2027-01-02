import { useEffect, useState } from "react";
import { currentSearch, navigate } from "./router";

/** Leads an old `?section=` link to where its screen went. Read while rendering: the side list rewrites an unknown section after that. */
export function useMovedSection(moved: RegExp, to: string) {
  const [target] = useState(() => moved.test(new URLSearchParams(currentSearch()).get("section") ?? "") ? to : null);
  useEffect(() => {
    if (target !== null) navigate(target, true);
  }, [target]);
}
