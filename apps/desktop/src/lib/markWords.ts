/** The endings a word is found without, as the search finds `policies` for `policy`. */
const ENDINGS = /(ations?|ements?|ments?|ingly|edly|ings?|ies|ied|ed|es|ly|s|y|e)$/u;

/** The start a word shares with its other endings; short words stay whole. */
function stem(word: string): string {
  const cut = word.replace(ENDINGS, "");
  return cut.length >= 3 ? cut : word;
}

/** The words of a search that can be marked: filters, signs and words left out are not. */
export function searchedWords(query: string): string[] {
  return query.split(/\s+/)
    .filter((part) => !part.startsWith("-") && !/^\p{L}+:/u.test(part) && part !== "OR" && part !== "AND")
    .flatMap((part) => part.toLowerCase().split(/[^\p{L}\p{N}_]+/u))
    .filter((word) => word.length > 1);
}

/** `text` with `<mark>` around each word that is one of `words`, its other endings included. */
export function markWords(text: string, words: string[]): string {
  const stems = words.map(stem);
  if (!stems.length) return text;
  return text.replace(/[\p{L}\p{N}]+/gu, (word) => {
    const lower = word.toLowerCase();
    return stems.some((one) => lower.startsWith(one) && (one.length >= 3 || lower === one)) ? `<mark>${word}</mark>` : word;
  });
}
