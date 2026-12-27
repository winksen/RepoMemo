export interface Cue { at: number; text: string }

export const isRecording = (path: string) => /\.(mp3|wav|m4a|ogg|flac|mp4|webm|mov)$/i.test(path);
export const isVideo = (path: string) => /\.(mp4|webm|mov)$/i.test(path);

/** `h:mm:ss`, with or without hours and fractions, in seconds. */
export function seconds(time: string): number {
  return time.replace(",", ".").split(":").reduce((total, part) => total * 60 + Number(part), 0);
}

/** The cues of a .vtt or .srt file: each starts where its time line says. */
export function parseCues(source: string): Cue[] {
  return source.replace(/\r/g, "").split(/\n{2,}/).flatMap((block) => {
    const lines = block.split("\n");
    const at = lines.findIndex((line) => line.includes("-->"));
    if (at < 0) return [];
    const text = lines.slice(at + 1).join(" ").replace(/<[^>]*>/g, "").trim();
    return text ? [{ at: seconds(lines[at].split("-->")[0].trim()), text }] : [];
  });
}
