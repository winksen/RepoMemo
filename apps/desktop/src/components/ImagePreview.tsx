import { useEffect, useState } from "react";
import { PreviewFailed } from "./PreviewFailed";
import { Button } from "./ui/button";
import { Tooltip } from "./ui/tooltip";
import { downloadSharedArtifactFile } from "../lib/sharedApi";

/** Image types that can be opened on their own: they cannot run scripts. */
const RASTER_TYPE = /^image\/(png|jpeg|gif|webp|bmp)$/;

/**
 * How an image can be found (V0.6.21), from what is indexed for it: a description of the picture, or only its name and
 * path. Nothing is claimed about the picture's content unless something described it.
 */
export function imageSearchability(chunks: { heading_path: string | null }[]): { state: "pending" | "described" | "read" | "metadata"; text: string } {
  if (chunks.some((chunk) => chunk.heading_path === "Visual description")) {
    return { state: "described", text: "Searchable by an AI description of what the picture shows. The description is generated, so check it against the image." };
  }
  if (chunks.some((chunk) => chunk.heading_path === "Text in the picture")) {
    return { state: "read", text: "Searchable by the words read in the picture. Text recognition makes mistakes, so check them against the image." };
  }
  if (chunks.length > 0) {
    return { state: "metadata", text: "Searchable by its name and path only. Nothing in the picture itself is searchable; an administrator can add an image AI provider in Settings to describe it." };
  }
  return { state: "pending", text: "Not indexed yet, so it is not searchable." };
}

/**
 * The stored image, fetched with the user's session and shown at its natural size up to the panel width.
 * A blob URL belongs to this app's origin, so only raster images are offered in a tab of their own: an SVG
 * (or a file served with any other type) opened that way would run its scripts with the user's session.
 * Inside `<img>` an SVG never runs scripts.
 */
export function ImagePreview({ accessToken, artifactId, onNext, onPrevious, title }: { accessToken: string; artifactId: string; onNext?: () => void; onPrevious?: () => void; title: string }) {
  const [zoom, setZoom] = useState(1);
  const [turn, setTurn] = useState(0);
  const [image, setImage] = useState<{ url: string; openable: boolean } | null>(null);
  const [failed, setFailed] = useState(false);
  const [unreadable, setUnreadable] = useState(false);

  useEffect(() => {
    let cancelled = false;
    let objectUrl: string | null = null;
    setImage(null);
    setFailed(false);
    setUnreadable(false);
    downloadSharedArtifactFile(accessToken, artifactId)
      .then((blob) => {
        if (cancelled) return;
        const openable = RASTER_TYPE.test(blob.type);
        objectUrl = URL.createObjectURL(blob);
        setImage({ url: objectUrl, openable });
      })
      .catch(() => { if (!cancelled) setFailed(true); });
    return () => { cancelled = true; if (objectUrl) URL.revokeObjectURL(objectUrl); };
  }, [accessToken, artifactId]);

  if (failed) return <PreviewFailed accessToken={accessToken} artifactId={artifactId} filename={title} reason="The image could not be loaded." />;
  if (!image) return <div aria-busy="true" className="shared-image-preview loading" />;
  // HEIC photos: Safari shows them, other browsers do not (V0.14.56).
  if (unreadable) return <p className="shared-muted-copy">This browser cannot show this kind of picture. <a download={title} href={image.url}>Download it</a> to open it on this device.</p>;
  const picture = <img alt={title} onError={() => setUnreadable(true)} src={image.url} style={{ transform: `rotate(${turn}deg) scale(${zoom})` }} />;
  const zoomBy = (factor: number) => setZoom((current) => Math.min(4, Math.max(0.25, current * factor)));
  const keys: Record<string, (() => void) | undefined> = {
    "+": () => zoomBy(1.25), "=": () => zoomBy(1.25), "-": () => zoomBy(0.8), "0": () => { setZoom(1); setTurn(0); },
    r: () => setTurn((current) => (current + 90) % 360), ArrowLeft: onPrevious, ArrowRight: onNext,
  };
  // Zoom, turn and step through a folder's pictures (V0.14.153), by button or key.
  return <div aria-label="Picture. Plus and minus zoom, R turns, arrows step through the folder." onKeyDown={(event) => { const act = keys[event.key]; if (act && !event.ctrlKey && !event.metaKey && !event.altKey) { event.preventDefault(); act(); } }} role="group" tabIndex={0}>
    <div className="shared-image-tools">
      {onPrevious || onNext ? <><Button disabled={!onPrevious} onClick={onPrevious} type="button" variant="secondary">Previous picture</Button><Button disabled={!onNext} onClick={onNext} type="button" variant="secondary">Next picture</Button></> : null}
      <Button onClick={() => zoomBy(0.8)} type="button" variant="secondary">Zoom out</Button>
      <Button onClick={() => zoomBy(1.25)} type="button" variant="secondary">Zoom in</Button>
      <Button onClick={() => setTurn((current) => (current + 90) % 360)} type="button" variant="secondary">Turn</Button>
    </div>
    <div className="shared-image-view">{image.openable ? <Tooltip content={"Open full size"}><a className="shared-image-preview" href={image.url} rel="noopener noreferrer" target="_blank">{picture}</a></Tooltip> : <div className="shared-image-preview">{picture}</div>}</div>
  </div>;
}
