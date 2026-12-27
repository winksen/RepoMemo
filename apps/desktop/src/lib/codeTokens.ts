export type CodeToken = { text: string; kind: "comment" | "string" | "number" | "keyword" | "plain" };

const KEYWORDS = "abstract|and|as|async|await|break|case|catch|class|const|continue|def|default|defer|do|elif|else|enum|except|export|extends|false|finally|fn|for|from|func|function|go|if|impl|implements|import|in|interface|is|let|match|mod|module|mut|new|nil|none|not|null|or|package|pass|private|protected|pub|public|raise|return|select|self|static|struct|super|switch|this|throw|trait|true|try|type|typeof|undefined|use|var|void|where|while|with|yield";

/**
 * The parts of one line of code, for colour (V0.14.149).
 * shortcut: a line at a time, so a comment or a string that spans lines is coloured on its first line only; a highlighter
 * library when that matters.
 */
export function codeTokens(line: string, language: string | null): CodeToken[] {
  const comment = /python|shell|ruby|yaml|toml|perl|powershell|dockerfile|makefile/i.test(language ?? "") ? "#.*" : /sql|lua|haskell/i.test(language ?? "") ? "--.*" : "\\/\\/.*|\\/\\*.*?(?:\\*\\/|$)";
  const pattern = new RegExp(`(${comment})|("(?:\\\\.|[^"\\\\])*"|'(?:\\\\.|[^'\\\\])*'|\`(?:\\\\.|[^\`\\\\])*\`)|\\b(\\d[\\d_.]*)\\b|\\b(${KEYWORDS})\\b`, "gi");
  const tokens: CodeToken[] = [];
  let end = 0;
  for (const match of line.matchAll(pattern)) {
    if (match.index > end) tokens.push({ text: line.slice(end, match.index), kind: "plain" });
    tokens.push({ text: match[0], kind: match[1] ? "comment" : match[2] ? "string" : match[3] ? "number" : "keyword" });
    end = match.index + match[0].length;
  }
  if (end < line.length) tokens.push({ text: line.slice(end), kind: "plain" });
  return tokens;
}
