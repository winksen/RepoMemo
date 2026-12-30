import * as DialogPrimitive from "@radix-ui/react-dialog";
import { useId, useRef, type FormEvent, type MouseEvent, type ReactNode } from "react";
import { currentOpener, restoreFocus, type FocusAnchor } from "../../lib/focusReturn";
import { XIcon as X } from "@phosphor-icons/react";
import { Button } from "./button";
import { ICON_SIZE } from "./icon";
import { IconButton } from "./icon-button";

/** `sm` 420 px (a question), `md` 560 px (a small form), `lg` 760 px (long content): the only three widths of a dialog. */
export type DialogSize = "sm" | "md" | "lg";

const FIRST_FIELD = "input:not([type=hidden]):not([disabled]):not([readonly]), textarea:not([disabled]):not([readonly]), select:not([disabled]), [role=combobox]:not([disabled])";

/**
 * A centered modal with a title, optional description and a footer of actions.
 * It focuses its first field when it opens (Radix focuses the first control otherwise),
 * Escape closes it, focus returns to what opened it (or, if that is gone, to its neighbour),
 * and Cancel comes before the decisive action in the footer.
 * Give it `onSubmit` for a dialog with fields: Enter in a field runs it, and the
 * decisive button in the footer says `type="submit"`.
 * A dialog with a body starts with a skip link (V0.3.25), reached by going back from the first field,
 * that jumps over a long body to the buttons.
 */
export function Dialog({
  children,
  className,
  description,
  footer,
  onClose,
  onSubmit,
  open,
  size,
  title,
}: {
  children?: ReactNode;
  className?: string;
  description?: ReactNode;
  footer: ReactNode;
  onClose: () => void;
  onSubmit?: () => void;
  open: boolean;
  /** `md` when the dialog has a body, `sm` when it only asks a question. */
  size?: DialogSize;
  title: string;
}) {
  const content = useRef<HTMLDivElement>(null);
  const opener = useRef<FocusAnchor | null>(null);
  const wasOpen = useRef(false);
  // Noted while the opening control still has focus, before the dialog takes it.
  if (open && !wasOpen.current) opener.current = currentOpener();
  wasOpen.current = open;
  const footerId = useId();
  const width = `rm-dialog-${size ?? (children ? "md" : "sm")}`;
  const body = <>
    {children ? <div className="rm-dialog-body">{children}</div> : null}
    <div className="rm-dialog-footer" id={footerId}>{footer}</div>
  </>;
  function submit(event: FormEvent) {
    event.preventDefault();
    onSubmit?.();
  }
  function skipToButtons(event: MouseEvent) {
    event.preventDefault();
    content.current?.querySelector<HTMLElement>(".rm-dialog-footer button:not(:disabled), .rm-dialog-footer a[href]")?.focus();
  }
  return (
    <DialogPrimitive.Root onOpenChange={(next) => { if (!next) onClose(); }} open={open}>
      <DialogPrimitive.Portal>
        <DialogPrimitive.Overlay className="rm-dialog-overlay" />
        <DialogPrimitive.Content
          className={className ? `rm-dialog ${width} ${className}` : `rm-dialog ${width}`}
          onOpenAutoFocus={(event) => {
            const field = content.current?.querySelector<HTMLElement>(FIRST_FIELD);
            // Without a field the first control takes it, which must not be the skip link.
            const target = field ?? content.current?.querySelector<HTMLElement>("button:not(:disabled), [href]:not(.rm-dialog-skip), [tabindex]:not([tabindex='-1'])");
            if (!target) return;
            event.preventDefault();
            target.focus();
          }}
          onCloseAutoFocus={(event) => {
            if (opener.current && restoreFocus(opener.current)) event.preventDefault();
          }}
          ref={content}
        >
          <DialogPrimitive.Close asChild>
            <IconButton appearance="plain" className="rm-dialog-close" label="Close dialog" size="sm" type="button"><X size={ICON_SIZE.md} /></IconButton>
          </DialogPrimitive.Close>
          <DialogPrimitive.Title className="rm-dialog-title">{title}</DialogPrimitive.Title>
          {description ? <DialogPrimitive.Description className="rm-dialog-description">{description}</DialogPrimitive.Description> : null}
          {children ? <a className="rm-skip-link rm-dialog-skip" href={`#${footerId}`} onClick={skipToButtons}>Skip to the buttons</a> : null}
          {onSubmit ? <form className="rm-dialog-form" onSubmit={submit}>{body}</form> : body}
        </DialogPrimitive.Content>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  );
}

export function DialogCancel({ label = "Cancel", onClick }: { label?: string; onClick: () => void }) {
  return <Button onClick={onClick} type="button" variant="secondary">{label}</Button>;
}
