import { useEffect, useState } from "react";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { opensSearch } from "../lib/shortcuts";
import { CrossWorkspaceSearch } from "./CrossSearch";

/** The search over every workspace, opened from any page by one key (V0.14.119). Escape gives the page back as it was. */
export function SearchAnywhere({ accessToken }: { accessToken: string }) {
  const [open, setOpen] = useState(false);
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (!opensSearch(event)) return;
      event.preventDefault();
      setOpen((shown) => !shown);
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const close = () => setOpen(false);
  return <Dialog className="shared-cross-search-dialog" description="One search over the evidence and memory of every workspace you can read." footer={<DialogCancel label="Close" onClick={close} />} onClose={close} open={open} size="lg" title="Search all workspaces">
    <CrossWorkspaceSearch accessToken={accessToken} heading={false} onOpened={close} />
  </Dialog>;
}
