import { ChatCircle } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "../../components/ui/button";
import { Checkbox } from "../../components/ui/checkbox";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { createSharedChatDestination, deleteSharedChatDestination, listSharedChatDestinations, sendSharedChatDigest, testSharedChatDestination, updateSharedChatDestination, type ChatDestinations } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import { apiMessage, formatTime } from "../format";

/** What a digest is, in words: a count and a link, never a title or a name. */
export function digestLabel(digest: string): string {
  if (digest === "review") return "Review: items past their review date";
  if (digest === "projects") return "Projects: open tasks past their due date";
  return digest;
}

/** What a destination's last send says. */
export function lastSendWords(destination: { last_sent_at: string | null; last_error: string | null }): string {
  if (destination.last_error) return `The last send failed: ${destination.last_error}. It is tried again at the next pass.`;
  return destination.last_sent_at ? `Last sent ${formatTime(destination.last_sent_at)}.` : "Nothing sent yet.";
}

/**
 * Slack destinations for a workspace's daily digests (V0.11.25), for administrators. A digest is a count and a link; the channel's address is
 * kept sealed and never shown again. A test sends a message with no workspace content, and removing a destination stops all messages.
 */
export function ChatDestinationsPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const confirm = useConfirm();
  const key = workspaceKeys.chatDestinations(workspaceId);
  const [data] = useServerState<ChatDestinations>({ key, fetch: () => listSharedChatDestinations(accessToken, workspaceId), initial: { destinations: [], digests: [], available: true } });
  const [name, setName] = useState("");
  const [url, setUrl] = useState("");
  const [digests, setDigests] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await invalidateKeys([key]); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }
  const add = () => attempt(async () => {
    await createSharedChatDestination(accessToken, workspaceId, { name: name.trim(), url: url.trim(), digests });
    setName(""); setUrl(""); setDigests([]);
    showToast("success", "Destination added. The address is sealed and will not be shown again.");
  }, "The destination could not be added.");
  const test = (id: string) => attempt(async () => {
    const result = await testSharedChatDestination(accessToken, id);
    showToast(result.delivered ? "success" : "error", result.delivered ? "The test message was sent. Look for it in the channel." : `The test message was not delivered: ${result.error ?? "no reason given"}.`);
  }, "The test could not be sent.");
  const digestNow = (id: string) => attempt(async () => {
    const result = await sendSharedChatDigest(accessToken, id);
    showToast("success", result.sent.length ? `Sent: ${result.sent.join(", ")}.` : "Nothing to send: a digest already went today, or there is nothing to report.");
  }, "The digest could not be sent.");
  const remove = async (id: string, destinationName: string) => {
    if (!(await confirm({ action: "Remove", danger: true, description: "Nothing more is sent to it.", title: `Remove ${destinationName}?` }))) return;
    await attempt(async () => { await deleteSharedChatDestination(accessToken, id); showToast("success", "Destination removed. Nothing more is sent."); }, "The destination could not be removed.");
  };

  return (
    <section className="shared-settings-group">
      <PanelHeading description="administrators" icon={ChatCircle} title="Slack digests" />
      <p className="shared-muted-copy">Send a daily digest to a Slack channel. A digest is a count and a link, such as “3 items are due for review”: no title, no excerpt, no name. Each goes to a channel at most once a day, and nothing is sent when there is nothing to report.</p>
      {!data.available ? <p role="status">Chat digests are off: the server's operator has not allowed hooks.slack.com (REPOMEMO_OUTBOUND_HOSTS).</p> : null}
      {data.destinations.length ? <ul>{data.destinations.map((destination) => (
        <li key={destination.id}>
          <strong>{destination.name}</strong> <span className="shared-muted-copy">{destination.host}. {destination.enabled ? "On" : "Off"}. {destination.digests.map(digestLabel).join("; ") || "No digest chosen"}. {lastSendWords(destination)}</span>
          <Button disabled={busy} onClick={() => void attempt(async () => { await updateSharedChatDestination(accessToken, destination.id, { enabled: !destination.enabled }); }, "That could not be changed.")} type="button" variant="secondary">{destination.enabled ? "Turn off" : "Turn on"}</Button>
          <Button disabled={busy || !destination.enabled} onClick={() => void test(destination.id)} type="button" variant="secondary">Send a test</Button>
          <Button disabled={busy || !destination.enabled} onClick={() => void digestNow(destination.id)} type="button" variant="secondary">Send the digest now</Button>
          <Button disabled={busy} onClick={() => void remove(destination.id, destination.name)} type="button" variant="secondary">Remove</Button>
        </li>
      ))}</ul> : <p className="shared-muted-copy">No Slack channel yet.</p>}
      {data.available ? (
        <div className="shared-task-label-edit">
          <Field label="Name"><Input maxLength={80} onChange={(event) => setName(event.target.value)} value={name} /></Field>
          <Field label="Slack incoming-webhook address"><Input autoComplete="off" onChange={(event) => setUrl(event.target.value)} placeholder="https://hooks.slack.com/services/…" type="password" value={url} /></Field>
          <fieldset><legend>Digests</legend>{data.digests.map((digest) => <Checkbox checked={digests.includes(digest)} key={digest} label={digestLabel(digest)} onCheckedChange={(checked) => setDigests(checked ? [...digests, digest] : digests.filter((entry) => entry !== digest))} />)}</fieldset>
          <Button busy={busy} disabled={!name.trim() || !url.trim() || digests.length === 0} onClick={() => void add()} type="button" variant="main">Add destination</Button>
        </div>
      ) : null}
    </section>
  );
}
