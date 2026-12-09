const GUIDE = "https://github.com/winksen/RepoMemo/blob/main/docs/USER_GUIDE.md";

/** A link to the part of the user guide that holds what a panel no longer says (the rule of DESIGN.md › Words). */
export function LearnMore({ topic }: { topic: string }) {
  return <a href={`${GUIDE}#${topic}`} rel="noreferrer" target="_blank">Learn more</a>;
}
