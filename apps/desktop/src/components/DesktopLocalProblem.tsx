import { desktopServer, localServer } from "../lib/desktop";
import { apiMessage } from "../web/format";
import { AuthFrame } from "./AuthFrame";
import { Button } from "./ui/button";
import { showToast } from "./ui/toast";

/** The server on this computer did not start (V0.11.252): what it said, its log, and the other ways forward. */
export function DesktopLocalProblem({ problem, onRetry }: { problem: string; onRetry: () => void }) {
  const failed = (message: string) => (error: unknown) => showToast("error", apiMessage(error, message));
  return (
    <AuthFrame copy="Your workspaces are safe on this computer." eyebrow="Desktop app" formLabel="RepoMemo did not start" introLabel="RepoMemo desktop" title="RepoMemo did not start." trust={[]}>
      <div className="shared-auth-heading">
        <p className="shared-eyebrow">On this computer</p>
        <h2>The server did not start</h2>
        <p>{problem}</p>
      </div>
      <div className="shared-auth-form">
        <Button onClick={onRetry} type="button" variant="main">Try again</Button>
        <Button onClick={() => void localServer.openLogs().catch(failed("The logs could not be opened."))} type="button" variant="secondary">Open logs</Button>
        <Button onClick={() => void desktopServer.forget().catch(failed("The app could not switch."))} type="button" variant="secondary">Connect to a team server</Button>
      </div>
    </AuthFrame>
  );
}
