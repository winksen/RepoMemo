import { useEffect, useState, type ReactNode } from "react";
import { Button } from "./ui/button";
import { Dialog, DialogCancel } from "./ui/dialog";
import { Field } from "./ui/field";
import { Input } from "./ui/input";

/** What a person types to confirm a critical action on a workspace: `organization/workspace`. */
export function workspacePhrase(organizationName: string | undefined, workspaceName: string): string {
  return organizationName ? `${organizationName}/${workspaceName}` : workspaceName;
}

/**
 * The dialog before a critical action: it says what will happen, and the decisive button works only once the person has
 * typed `phrase`. `warning` is the line about what can be undone; by default nothing can.
 */
export function TypeToConfirmDialog({ action, busy = false, children, description, onClose, onConfirm, open, phrase, ready = true, title, warning = "This action cannot be undone." }: {
  action: string;
  busy?: boolean;
  /** Anything else to settle before confirming, such as who receives the workspace. */
  children?: ReactNode;
  description: ReactNode;
  onClose: () => void;
  onConfirm: () => void;
  open: boolean;
  phrase: string;
  /** `false` while something in `children` is still to be chosen. */
  ready?: boolean;
  title: string;
  warning?: string;
}) {
  const [typed, setTyped] = useState("");
  // Each opening starts empty.
  useEffect(() => { if (!open) setTyped(""); }, [open]);
  const matches = typed.trim() === phrase;
  return (
    <Dialog
      description={description}
      footer={<><DialogCancel onClick={onClose} /><Button busy={busy} disabled={!matches || !ready || busy} type="submit" variant="danger">{action}</Button></>}
      onClose={onClose}
      onSubmit={() => { if (matches && ready && !busy) onConfirm(); }}
      open={open}
      size="md"
      title={title}
    >
      <p className="rm-type-confirm-warning"><strong>{warning}</strong></p>
      {children}
      <Field hint={<>Type <code>{phrase}</code> to confirm.</>} label="Workspace to confirm">
        <Input autoComplete="off" onChange={(event) => setTyped(event.target.value)} spellCheck={false} value={typed} />
      </Field>
    </Dialog>
  );
}
