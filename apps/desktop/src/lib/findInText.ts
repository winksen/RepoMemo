/** `text` cut around each place `words` occur, ignoring capitals: odd parts are the matches. */
export function splitOnWords(text: string, words: string): string[] {
  const wanted = words.trim();
  if (!wanted) return [text];
  return text.split(new RegExp(`(${wanted.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/\s+/g, "\\s+")})`, "giu"));
}
