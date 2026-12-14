import type { ReactNode } from "react";

/**
 * A limit's rule in words, written under its field (V0.11.359): "At most 200,000 tokens a day per person." from the value, or
 * what holds while the field is empty; then the field's own hint.
 */
export function limitRule(value: number | null | undefined, words: (count: string) => string, empty: string, hint?: ReactNode): ReactNode {
  return <><strong className="rm-limit-rule">{value ? words(value.toLocaleString()) : empty}</strong>{hint ? <> {hint}</> : null}</>;
}
