import { useEffect, useState } from "react";
import { getSharedArtifactMentions } from "../lib/sharedApi";
import type { ArtifactMention, ArtifactMentions } from "../types";
import { artifactTypeLabel } from "./format";
import { LearnMore } from "../components/ui/learn-more";

const KIND_LABEL: Record<string, string> = {
  file: "names the file",
  symbol: "names the symbol",
  commit: "names the commit",
  item: "refers to",
  link: "links here",
  attachment: "attached",
  import: "import",
};

function describe(mention: ArtifactMention) {
  const what = KIND_LABEL[mention.kind] ?? mention.kind;
  const label = mention.kind === "commit" ? mention.label.slice(0, 7) : mention.label;
  return label ? `${what} ${label}` : what;
}

/** Issues and pull requests that name this file, and the files, symbols and
 *  commits that this issue or pull request names (roadmap F17d). Shown only
 *  when there is something to show. */
export function ArtifactMentionsPanel({
  accessToken,
  artifactId,
  onOpenArtifact,
}: {
  accessToken: string;
  artifactId: string;
  onOpenArtifact: (artifactId: string) => void;
}) {
  const [mentions, setMentions] = useState<ArtifactMentions | null>(null);

  useEffect(() => {
    let current = true;
    setMentions(null);
    getSharedArtifactMentions(accessToken, artifactId)
      .then((result) => { if (current) setMentions(result); })
      .catch(() => { if (current) setMentions(null); });
    return () => { current = false; };
  }, [accessToken, artifactId]);

  if (!mentions || (!mentions.mentioned_in.length && !mentions.mentions.length && !mentions.thread.length)) return null;

  const list = (items: ArtifactMention[]) => <ul className="rm-mention-links">
    {items.map((mention) => <li key={`${mention.artifact_id}-${mention.kind}-${mention.label}`}>
      <button className="rm-map-link" onClick={() => onOpenArtifact(mention.artifact_id)} type="button">{mention.title}</button>
      <span className="rm-map-muted"> · {artifactTypeLabel(mention.artifact_type)} · {describe(mention)}</span>
    </li>)}
  </ul>;

  const linkedFrom = mentions.mentioned_in.filter((mention) => mention.kind === "link");
  const attachedTo = mentions.mentioned_in.filter((mention) => mention.kind === "attachment");
  const mentionedIn = mentions.mentioned_in.filter((mention) => !["link", "attachment", "import"].includes(mention.kind));
  const usedBy = mentions.mentioned_in.filter((mention) => mention.kind === "import");
  const uses = mentions.mentions.filter((mention) => mention.kind === "import");
  const attachments = mentions.mentions.filter((mention) => mention.kind === "attachment");
  const named = mentions.mentions.filter((mention) => mention.kind !== "attachment" && mention.kind !== "import");

  return <section className="shared-record-panel">
    {mentions.thread.length ? <>
      <h2>Thread</h2>
      <p className="shared-muted-copy">The {mentions.thread.length} messages of this thread in the workspace, in the order they were sent.</p>
      <ol className="rm-mention-links">
        {mentions.thread.map((mail) => <li key={mail.artifact_id}>
          {mail.artifact_id === artifactId ? <span aria-current="true">{mail.title}</span>
            : <button className="rm-map-link" onClick={() => onOpenArtifact(mail.artifact_id)} type="button">{mail.title}</button>}
          <span className="rm-map-muted"> · {mail.label}</span>
        </li>)}
      </ol>
    </> : null}
    {attachedTo.length ? <>
      <h2>Attached to</h2>
      {list(attachedTo)}
    </> : null}
    {attachments.length ? <>
      <h2>Attachments</h2>
      <p className="shared-muted-copy">The files that came with this mail. Each is evidence of its own.</p>
      {list(attachments)}
    </> : null}
    {uses.length ? <>
      <h2>Uses</h2>
      <p className="shared-muted-copy">Files of this workspace that its code imports.</p>
      {list(uses)}
    </> : null}
    {usedBy.length ? <>
      <h2>Used by</h2>
      <p className="shared-muted-copy">Files whose code imports this one.</p>
      {list(usedBy)}
    </> : null}
    {linkedFrom.length ? <>
      <h2>Linked from</h2>
      <p className="shared-muted-copy">Documents with a link to this file.</p>
      {list(linkedFrom)}
    </> : null}
    {mentionedIn.length ? <>
      <h2>Mentioned in</h2>
      <p className="shared-muted-copy">Issues and pull requests that name this file, its symbols or its last commit, or refer to it. <LearnMore topic="mentions-detail" /></p>
      {list(mentionedIn)}
    </> : null}
    {named.length ? <>
      <h2>Mentions</h2>
      <p className="shared-muted-copy">Files this item names, in its text or through its commits, and the issues and pull requests it refers to (such as #12).</p>
      {list(named)}
    </> : null}
  </section>;
}
