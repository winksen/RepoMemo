import { useEffect, useRef, useState } from "react";
import { codeTokens } from "../lib/codeTokens";
import { navigate } from "../web/router";

/** A source file with numbered lines; a number links to its line, which opens in view (V0.14.149). */
export function CodeView({ language, linked = true, text }: { language: string | null; linked?: boolean; text: string }) {
  const [line, setLine] = useState(() => linked ? Number(new URLSearchParams(window.location.search).get("line")) || 0 : 0);
  const current = useRef<HTMLDivElement>(null);
  useEffect(() => { current.current?.scrollIntoView?.({ block: "center" }); }, []);

  function choose(next: number) {
    const parameters = new URLSearchParams(window.location.search);
    parameters.set("line", String(next));
    navigate(`${window.location.pathname}?${parameters.toString()}`, true);
    setLine(next);
  }

  return <div aria-label="File content" className="shared-content-preview shared-code" role="region" tabIndex={0}>
    {text.split("\n").map((content, index) => {
      const number = index + 1;
      return <div aria-current={number === line ? "location" : undefined} className="shared-code-line" key={number} ref={number === line ? current : undefined}>
        {linked ? <a href={`?line=${number}`} onClick={(event) => { event.preventDefault(); choose(number); }}>{number}</a> : <span>{number}</span>}
        <code>{codeTokens(content, language).map((token, part) => token.kind === "plain" ? token.text : <span className={`shared-code-${token.kind}`} key={part}>{token.text}</span>)}</code>
      </div>;
    })}
  </div>;
}
