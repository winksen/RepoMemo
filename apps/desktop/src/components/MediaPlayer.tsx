import { useRef, useState } from "react";
import { PreviewFailed } from "./PreviewFailed";
import { downloadSharedArtifactFile, readSharedPassages } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import { useObjectUrl } from "../lib/useObjectUrl";
import { isVideo, parseCues, seconds, type Cue } from "../lib/transcript";
import type { ArtifactSummary, ReadPassage } from "../types";

const clock = (at: number) => `${Math.floor(at / 3600)}:${String(Math.floor(at / 60) % 60).padStart(2, "0")}:${String(Math.floor(at) % 60).padStart(2, "0")}`;

/**
 * Plays a recording (V0.14.154). Its transcript is the .vtt or .srt file of the same name beside it, else what was
 * transcribed when it was indexed; a line plays from its time.
 */
export function MediaPlayer({ accessToken, artifact, captions }: { accessToken: string; artifact: ArtifactSummary; captions?: ArtifactSummary }) {
  const player = useRef<HTMLVideoElement>(null);
  const [broken, setBroken] = useState(false);
  const filename = artifact.path.split("/").pop() ?? artifact.title;
  const [file, , fileQuery] = useServerState<Blob | null>({
    key: workspaceKeys.artifactFile(artifact.workspace_id, artifact.id), fetch: () => downloadSharedArtifactFile(accessToken, artifact.id), initial: null, staleTime: 0,
  });
  const url = useObjectUrl(file);
  const [beside] = useServerState<Cue[]>({
    key: [...workspaceKeys.artifactFile(artifact.workspace_id, captions?.id ?? artifact.id), "cues"],
    fetch: async () => captions ? parseCues(await (await downloadSharedArtifactFile(accessToken, captions.id)).text()) : [],
    initial: [], enabled: Boolean(captions),
  });
  const [passages] = useServerState<ReadPassage[]>({
    key: workspaceKeys.passages(artifact.workspace_id, artifact.id, "all"), fetch: () => readSharedPassages(accessToken, artifact.id), initial: [], enabled: !captions,
  });
  const cues = captions ? beside : passages.flatMap((passage) => {
    const time = /^At (\d+:\d\d:\d\d)/.exec(passage.heading ?? "")?.[1];
    return time ? [{ at: seconds(time), text: passage.text }] : [];
  });
  const play = (at: number) => { if (player.current) { player.current.currentTime = at; void player.current.play(); } };
  const Element = isVideo(artifact.path) ? "video" : "audio";

  return <div className="shared-media">
    {fileQuery.isError || broken ? <PreviewFailed accessToken={accessToken} artifactId={artifact.id} filename={filename} reason={broken ? "This browser cannot play this kind of recording." : "The recording could not be loaded."} /> : url ? <Element aria-label={artifact.title} controls onError={() => setBroken(true)} ref={player} src={url} /> : <p className="shared-muted-copy">Loading the recording…</p>}
    {cues.length ? <ol aria-label="Transcript" className="shared-transcript">{cues.map((cue, index) => <li key={index}><button className="shared-transcript-line" disabled={!url} onClick={() => play(cue.at)} type="button"><time>{clock(cue.at)}</time> {cue.text}</button></li>)}</ol> : <p className="shared-muted-copy">No transcript. Add a .vtt or .srt file with the same name in the same folder.</p>}
  </div>;
}
