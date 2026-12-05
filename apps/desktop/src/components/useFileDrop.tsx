import { useEffect, useRef, useState, type DragEvent } from "react";

/**
 * Dropping files onto a part of the page (V0.11.53). Spread `props` on the element that takes the drop and show a
 * `DropHint` while `dragging`. With `enabled` false (a viewer) nothing is listened to and no zone appears. A zone inside
 * another takes the drop for itself; the outer one only stops showing its hint.
 */
export function useFileDrop(enabled: boolean, onFiles: (files: File[]) => void) {
  const [dragging, setDragging] = useState(false);
  // Entering a child leaves its parent, so the zone counts how deep the pointer is.
  const depth = useRef(0);
  const reset = () => { depth.current = 0; setDragging(false); };
  useEffect(() => {
    if (!dragging) return;
    window.addEventListener("dragend", reset);
    window.addEventListener("drop", reset, true);
    return () => { window.removeEventListener("dragend", reset); window.removeEventListener("drop", reset, true); };
  }, [dragging]);

  const carriesFiles = (event: DragEvent) => Array.from(event.dataTransfer?.types ?? []).includes("Files");
  const props = enabled ? {
    onDragEnter: (event: DragEvent) => {
      if (!carriesFiles(event)) return;
      event.preventDefault();
      depth.current += 1;
      setDragging(true);
    },
    onDragOver: (event: DragEvent) => {
      if (!carriesFiles(event)) return;
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
    },
    onDragLeave: (event: DragEvent) => {
      if (!carriesFiles(event)) return;
      depth.current = Math.max(0, depth.current - 1);
      if (depth.current === 0) setDragging(false);
    },
    onDrop: (event: DragEvent) => {
      if (!carriesFiles(event)) return;
      event.preventDefault();
      event.stopPropagation();
      reset();
      const files = Array.from(event.dataTransfer.files);
      if (files.length) onFiles(files);
    },
  } : {};
  return { dragging: enabled && dragging, props };
}

export function DropHint({ children }: { children: string }) {
  return <div aria-hidden="true" className="rm-drop-hint">{children}</div>;
}
