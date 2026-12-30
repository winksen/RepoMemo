import { WarningIcon as Warning } from "@phosphor-icons/react";
import { useEffect, useState } from "react";
import { getSharedHealth } from "../lib/sharedApi";
import { CLIENT_VERSION, stalePageNotice } from "../lib/versionCheck";
import { Dialog, DialogCancel } from "./ui/dialog";
import { ICON_SIZE } from "./ui/icon";

const REPOSITORY = "https://github.com/winksen/RepoMemo/blob/main";
const PAGES = [
  { file: "PRIVACY.md", name: "Privacy", what: "what stays on your server and what leaves it" },
  { file: "SUPPORT.md", name: "Support", what: "where to get help" },
  { file: "SECURITY.md", name: "Security", what: "how to report a problem privately" },
] as const;

/** What this is, which version, and where its promises are written (V0.11.271). */
export function AboutDialog({ onClose, open }: { onClose: () => void; open: boolean }) {
  const [mismatch, setMismatch] = useState<string | null>(null);
  // Asked on each opening: the server may have been updated since the page loaded. No answer, no warning.
  useEffect(() => {
    if (open) void getSharedHealth().then((health) => setMismatch(stalePageNotice(health.version))).catch(() => setMismatch(null));
  }, [open]);
  return (
    <Dialog
      description={`Version ${CLIENT_VERSION}. RepoMemo sends no telemetry.`}
      footer={<DialogCancel label="Close" onClick={onClose} />}
      onClose={onClose}
      open={open}
      title="About RepoMemo"
    >
      {mismatch ? <p className="rm-about-warning" role="status"><Warning aria-hidden="true" size={ICON_SIZE.md} weight="fill" /><span>{mismatch}</span></p> : null}
      <ul>
        {PAGES.map((page) => (
          <li key={page.file}><a href={`${REPOSITORY}/${page.file}`} rel="noreferrer" target="_blank">{page.name}</a>: {page.what}</li>
        ))}
      </ul>
    </Dialog>
  );
}
