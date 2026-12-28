import { reportServer, useConnectionProblem } from "../lib/connection";
import { queryClient } from "../lib/queryClient";
import { getSharedHealth } from "../lib/sharedApi";
import { ErrorScreen } from "./ErrorScreen";
import { Button } from "./ui/button";
import { showToast } from "./ui/toast";

/**
 * Takes the page's place while the connection is broken (V0.14.227). The page stays mounted underneath, hidden, so what was
 * being typed is still there when the connection returns.
 */
export function ConnectionScreen() {
  const problem = useConnectionProblem();
  if (!problem) return null;

  if (problem === "session") return <ErrorScreen
    actions={<Button onClick={() => window.location.replace("/login")} type="button" variant="main">Sign in again</Button>}
    description="Your session has ended or is no longer active. Sign in again to carry on."
    kind="session"
    title="You have been signed out"
  />;

  const retry = () => {
    if (!navigator.onLine) { showToast("error", "Still offline."); return; }
    getSharedHealth().then(() => { reportServer(false); return queryClient.invalidateQueries(); }, () => showToast("error", "The server still does not answer."));
  };
  return <ErrorScreen
    actions={<><Button onClick={retry} type="button" variant="main">Try again</Button><Button onClick={() => window.location.reload()} type="button" variant="secondary">Reload</Button></>}
    description={problem === "offline" ? "This device has no network. The page comes back as soon as it does." : "The server is not answering. It may be restarting; this page keeps trying."}
    kind={problem}
    title={problem === "offline" ? "You are offline" : "Can't reach the server"}
  />;
}
