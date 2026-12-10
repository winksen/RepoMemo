import { CLIENT_VERSION } from "../lib/versionCheck";
import { Dialog, DialogCancel } from "./ui/dialog";

const REPOSITORY = "https://github.com/winksen/RepoMemo/blob/main";
const PAGES = [
  { file: "PRIVACY.md", name: "Privacy", what: "what stays on your server and what leaves it" },
  { file: "SUPPORT.md", name: "Support", what: "where to get help" },
  { file: "SECURITY.md", name: "Security", what: "how to report a problem privately" },
] as const;

/** What this is, which version, and where its promises are written (V0.11.271). */
export function AboutDialog({ onClose, open }: { onClose: () => void; open: boolean }) {
  return (
    <Dialog
      description={`Version ${CLIENT_VERSION}. RepoMemo sends no telemetry.`}
      footer={<DialogCancel label="Close" onClick={onClose} />}
      onClose={onClose}
      open={open}
      title="About RepoMemo"
    >
      <ul>
        {PAGES.map((page) => (
          <li key={page.file}><a href={`${REPOSITORY}/${page.file}`} rel="noreferrer" target="_blank">{page.name}</a>: {page.what}</li>
        ))}
      </ul>
    </Dialog>
  );
}
