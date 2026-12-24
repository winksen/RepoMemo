import { useState } from "react";
import { SecretDialog } from "../../components/SecretDialog";
import { Button } from "../../components/ui/button";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Dropdown } from "../../components/ui/dropdown";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { showToast } from "../../components/ui/toast";
import { createProgramToken } from "../../lib/sharedApi";
import type { SystemUser } from "../../types";
import { apiMessage } from "../format";

/** Makes an account for a program with its first token (V0.12.179), or another token when `program` is given. */
export function ProgramDialog({ accessToken, onClose, onMade, program }: { accessToken: string; onClose: () => void; onMade: () => void; program?: SystemUser }) {
  const [name, setName] = useState("");
  const [scope, setScope] = useState("read");
  const [days, setDays] = useState("90");
  const [isBusy, setIsBusy] = useState(false);
  const [made, setMade] = useState<{ user: { display_name: string; email: string }; secret: string } | null>(null);

  async function make() {
    setIsBusy(true);
    try {
      setMade(await createProgramToken(accessToken, { name, scope, expires_in_days: Number(days) }, program?.id));
      onMade();
    } catch (error) { showToast("error", apiMessage(error, "The token could not be made.")); }
    finally { setIsBusy(false); }
  }

  if (made) return <SecretDialog description={`The program sends this token with every request. Add ${made.user.email} to the members of each workspace it should reach.`} onClose={onClose} title={`Token of ${made.user.display_name}`} value={made.secret} />;
  return <Dialog
    description={program ? "Earlier tokens go on until they end or you revoke them in the list of tokens." : "An account with a token and no password. It reaches nothing until you add it to a workspace."}
    footer={<><DialogCancel onClick={onClose} /><Button busy={isBusy} disabled={!program && !name.trim()} type="submit" variant="main">{program ? "Make token" : "Make program"}</Button></>}
    onClose={onClose}
    onSubmit={() => void make()}
    open
    title={program ? `New token for ${program.display_name}` : "New program"}
  >
    {program ? null : <Field label="Name"><Input autoComplete="off" maxLength={80} onChange={(event) => setName(event.target.value)} placeholder="Nightly import" value={name} /></Field>}
    <Field label="It can"><Dropdown aria-label="What the token can do" onValueChange={setScope} options={[{ label: "Read", value: "read" }, { label: "Read and write", value: "write" }]} value={scope} /></Field>
    <Field label="The token works for"><Dropdown aria-label="How long the token works" onValueChange={setDays} options={["7", "30", "90", "365"].map((value) => ({ label: `${value} days`, value }))} value={days} /></Field>
  </Dialog>;
}
