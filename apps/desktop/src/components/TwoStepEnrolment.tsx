import { Button } from "./ui/button";
import { TwoStepPanel } from "./TwoStepPanel";

/**
 * What a person sees once two-step sign-in is required of them and the time to set it up is over (V0.11.33): only setting it up, then
 * going on. Everything else is refused by the server until they have done it.
 */
export function TwoStepEnrolment({ accessToken, onDone, onSignOut }: { accessToken: string; onDone: () => void; onSignOut: () => void }) {
  return (
    <main className="shared-two-step-gate">
      <h1>Set up two-step sign-in</h1>
      <p>Your administrator requires two-step sign-in and the time to set it up is over. Set it up here to continue.</p>
      <TwoStepPanel accessToken={accessToken} />
      <div className="shared-detail-actions">
        <Button onClick={onDone} type="button" variant="main">I have set it up: continue</Button>
        <Button onClick={onSignOut} type="button" variant="secondary">Sign out</Button>
      </div>
    </main>
  );
}
