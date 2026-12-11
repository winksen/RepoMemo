import { useMemo, type ReactNode } from "react";
import type { GlossaryTerm } from "../types";
import { Tooltip } from "./ui/tooltip";
import ReactMarkdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";

/**
 * Markdown from outside the page's own code: AI answers, notes, memory cards,
 * repository READMEs. Two rules keep it from phoning home or misleading
 * (review M5, L9):
 *
 * - **No images.** A remote image is a request the page makes for whoever
 *   wrote the Markdown, and its address can carry what the model was shown.
 *   Images become a note with their text and address.
 * - **Links say where they go.** The target host is shown next to the text and
 *   the link opens in a new tab without an opener or a referrer.
 */

/**
 * The host of an address that leaves this page's own origin, or null for anything else. The address is read
 * the way a browser reads it from this page, so `//host/path` and `\\host\path` (both go to another host
 * with this page's scheme) are external, while `/v1/files`, `#section` and `mailto:` are not (V0.2.147).
 */
export function externalHost(address: string | undefined): string | null {
  if (!address) return null;
  try {
    const base = typeof window === "undefined" ? undefined : window.location.href;
    const url = new URL(address, base);
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    return base && url.origin === new URL(base).origin ? null : url.host;
  } catch {
    return null;
  }
}

function plainText(children: ReactNode): string {
  if (typeof children === "string") return children;
  if (typeof children === "number") return String(children);
  if (Array.isArray(children)) return children.map(plainText).join("");
  return "";
}

const components: Components = {
  img({ alt, src }) {
    const target = typeof src === "string" ? src : "";
    return (
      <span className="shared-markdown-blocked-image" title={target || undefined}>
        Image not loaded{alt ? `: ${alt}` : ""}{target ? ` (${externalHost(target) ?? target})` : ""}
      </span>
    );
  },
  a({ href, children }) {
    const host = externalHost(href);
    if (!host) {
      // Anchors inside the page, mail links and anything else that is not a web address.
      return <a href={href} rel="noopener noreferrer">{children}</a>;
    }
    // Only name the host again when the text does not already show it.
    const showsTarget = plainText(children).includes(host);
    return (
      <>
        <a href={href} rel="noopener noreferrer nofollow" target="_blank" title={href}>{children}</a>
        {showsTarget ? null : <span className="shared-markdown-link-target"> ({host})</span>}
      </>
    );
  },
};

type HastNode = { type: string; tagName?: string; value?: string; properties?: Record<string, unknown>; children?: HastNode[] };

/**
 * A rehype step that wraps each word of the text in a span that eases in, one after the other (V0.9.150). The whole reveal lasts at
 * most about two seconds however long the answer is. Code blocks are left as they are.
 */
function revealWords() {
  return (tree: HastNode) => {
    let total = 0;
    const count = (node: HastNode) => {
      if (node.type === "text") total += (node.value ?? "").split(/\s+/).filter(Boolean).length;
      else if (node.tagName !== "pre") node.children?.forEach(count);
    };
    count(tree);
    const step = Math.min(35, 2000 / Math.max(total, 1));
    let index = 0;
    const wrap = (node: HastNode) => {
      if (!node.children || node.tagName === "pre") return;
      node.children = node.children.flatMap((child): HastNode[] => {
        if (child.type !== "text") { wrap(child); return [child]; }
        return (child.value ?? "").split(/(\s+)/).filter((part) => part !== "").map((part): HastNode => /^\s+$/.test(part)
          ? { type: "text", value: part }
          : { type: "element", tagName: "span", properties: { className: ["shared-word"], style: `animation-delay:${Math.round(index++ * step)}ms` }, children: [{ type: "text", value: part }] });
      });
    };
    wrap(tree);
  };
}

/** One expression for every name and synonym of the approved terms, longest first, so "cold storage" wins over "cold". */
export function termPattern(terms: GlossaryTerm[]): { pattern: RegExp; definitions: Map<string, string> } | null {
  const definitions = new Map<string, string>();
  for (const term of terms) {
    if (term.state !== "approved" || !term.definition.trim()) continue;
    for (const name of [term.term, ...term.synonyms]) if (name.trim() && !definitions.has(name.toLowerCase())) definitions.set(name.toLowerCase(), term.definition);
  }
  if (!definitions.size) return null;
  const names = [...definitions.keys()].sort((left, right) => right.length - left.length).map((name) => name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return { pattern: new RegExp(`(?<![\\p{L}\\p{N}_])(${names.join("|")})(?![\\p{L}\\p{N}_])`, "giu"), definitions };
}

/** The elements whose words are never defined: code, links and headings. */
const NO_TERMS = new Set(["pre", "code", "a", "h1", "h2", "h3", "h4", "h5", "h6"]);
/** The elements that hold a paragraph of words: each term is marked once in each. */
const PARAGRAPHS = new Set(["p", "li", "td", "th", "blockquote"]);

/**
 * A rehype step that marks the first use of each approved term in each paragraph (V0.11.302), so the page can show its definition. It
 * reads text only: never code, a link or a heading.
 */
export function defineTerms(found: { pattern: RegExp; definitions: Map<string, string> }) {
  return () => (tree: HastNode) => {
    const mark = (node: HastNode, seen: Set<string>) => {
      if (!node.children || NO_TERMS.has(node.tagName ?? "")) return;
      const own = PARAGRAPHS.has(node.tagName ?? "") ? new Set<string>() : seen;
      node.children = node.children.flatMap((child): HastNode[] => {
        if (child.type !== "text") { mark(child, own); return [child]; }
        const text = child.value ?? "";
        const pieces: HastNode[] = [];
        let from = 0;
        for (const match of text.matchAll(found.pattern)) {
          const key = match[0].toLowerCase();
          if (own.has(key)) continue;
          own.add(key);
          if (match.index > from) pieces.push({ type: "text", value: text.slice(from, match.index) });
          pieces.push({ type: "element", tagName: "span", properties: { className: ["rm-term"], dataDefinition: found.definitions.get(key) ?? "" }, children: [{ type: "text", value: match[0] }] });
          from = match.index + match[0].length;
        }
        if (!pieces.length) return [child];
        if (from < text.length) pieces.push({ type: "text", value: text.slice(from) });
        return pieces;
      });
    };
    mark(tree, new Set());
  };
}

const withTerms: Components = {
  ...components,
  span({ node, children, className, ...rest }) {
    const definition = (node?.properties as Record<string, unknown> | undefined)?.dataDefinition;
    if (typeof definition === "string" && definition) {
      return <Tooltip content={definition}><span className="rm-term" tabIndex={0}>{children}</span></Tooltip>;
    }
    return <span className={className} {...rest}>{children}</span>;
  },
};

/**
 * `animate` eases the words in one by one: for an answer that has just arrived, not for one read back from the history. `terms` are the
 * workspace's glossary: each approved term, at its first use in a paragraph, shows its definition on hover and on focus.
 */
export function SafeMarkdown({ animate = false, children, terms }: { animate?: boolean; children: string; terms?: GlossaryTerm[] }) {
  const found = useMemo(() => (terms ? termPattern(terms) : null), [terms]);
  const plugins = [...(found ? [defineTerms(found)] : []), ...(animate ? [revealWords] : [])];
  return <ReactMarkdown components={found ? withTerms : components} rehypePlugins={plugins} remarkPlugins={[remarkGfm]}>{children}</ReactMarkdown>;
}
