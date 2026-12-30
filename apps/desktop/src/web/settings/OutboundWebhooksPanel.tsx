import { WebhooksLogoIcon as Webhook } from "@phosphor-icons/react";
import { useState } from "react";
import { SecretDialog } from "../../components/SecretDialog";
import { Button } from "../../components/ui/button";
import { Checkbox } from "../../components/ui/checkbox";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { createSharedOutboundEndpoint, deleteSharedOutboundEndpoint, listSharedOutboundDeliveries, listSharedOutboundEndpoints, rotateSharedOutboundSecret, testSharedOutboundEndpoint, updateSharedOutboundEndpoint, type OutboundDelivery, type OutboundEndpoints } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import { apiMessage, formatTime } from "../format";
import { LearnMore } from "../../components/ui/learn-more";
import { SHORT_NAME_CHARS } from "../../lib/limits";

/** A delivery's state in words: what happened and, while it is retried, when it is tried next. */
export function deliveryWords(delivery: Pick<OutboundDelivery, "status" | "attempts" | "last_status_code" | "last_error" | "next_attempt_at">): string {
  const attempts = `${delivery.attempts} ${delivery.attempts === 1 ? "attempt" : "attempts"}`;
  if (delivery.status === "delivered") return `Delivered after ${attempts}`;
  if (delivery.status === "cancelled") return "Cancelled: the endpoint was turned off or is no longer approved";
  const why = delivery.last_error ?? (delivery.last_status_code ? `the receiver answered ${delivery.last_status_code}` : "no answer");
  if (delivery.status === "failed") return `Given up after ${attempts}: ${why}`;
  return `Waiting (${attempts} so far): ${why}${delivery.next_attempt_at ? `; next try ${formatTime(delivery.next_attempt_at)}` : ""}`;
}

/** The event names a person reads, without the dots. */
export function eventLabel(event: string): string {
  return event.replace(".", " ").replace(/_/g, " ");
}

/**
 * Signed outbound webhooks (V0.11.23), for administrators. Nothing can be added until the server's operator names the allowed hosts. An
 * endpoint receives the events it chose, each carrying identifiers and counts, never titles or text, signed with a secret that is shown once.
 */
export function OutboundWebhooksPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const confirm = useConfirm();
  const key = workspaceKeys.outbound(workspaceId);
  const [data] = useServerState<OutboundEndpoints>({ key, fetch: () => listSharedOutboundEndpoints(accessToken, workspaceId), initial: { endpoints: [], events: [], available: true } });
  const [name, setName] = useState("");
  const [url, setUrl] = useState("");
  const [events, setEvents] = useState<string[]>([]);
  const [secret, setSecret] = useState<{ title: string; value: string } | null>(null);
  const [openId, setOpenId] = useState<string | null>(null);
  const [deliveries, setDeliveries] = useState<OutboundDelivery[]>([]);
  const [busy, setBusy] = useState(false);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await invalidateKeys([key]); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }
  const showDeliveries = async (id: string) => {
    setOpenId(id);
    try { setDeliveries(await listSharedOutboundDeliveries(accessToken, id)); } catch (error) { showToast("error", apiMessage(error, "The deliveries could not be listed.")); }
  };
  const add = () => attempt(async () => {
    const made = await createSharedOutboundEndpoint(accessToken, workspaceId, { name: name.trim(), url: url.trim(), events });
    setName(""); setUrl(""); setEvents([]);
    setSecret({ title: `Signing secret for ${made.endpoint.name}`, value: made.secret });
  }, "The endpoint could not be added.");
  const rotate = async (endpointId: string, endpointName: string) => {
    if (!(await confirm({ action: "Replace", description: "The old secret stops working at once. The new one is shown once.", title: `Replace the secret of ${endpointName}?` }))) return;
    await attempt(async () => { const answer = await rotateSharedOutboundSecret(accessToken, endpointId); setSecret({ title: `New signing secret for ${endpointName}`, value: answer.secret }); }, "The secret could not be replaced.");
  };
  const test = (endpointId: string) => attempt(async () => {
    await testSharedOutboundEndpoint(accessToken, endpointId);
    showToast("success", "A test event was queued. It carries no workspace content.");
    if (openId === endpointId) await showDeliveries(endpointId);
  }, "The test could not be queued.");
  const remove = async (endpointId: string, endpointName: string) => {
    if (!(await confirm({ action: "Remove", danger: true, description: "Anything still queued for it is cancelled.", title: `Remove ${endpointName}?` }))) return;
    await attempt(async () => { await deleteSharedOutboundEndpoint(accessToken, endpointId); showToast("success", "Endpoint removed."); }, "The endpoint could not be removed.");
  };

  return (
    <section className="shared-settings-group">
      <PanelHeading icon={Webhook} title="Outbound webhooks" />
      <p className="shared-muted-copy">Sends signed events, with identifiers and counts only, to your own system. <LearnMore topic="outbound-webhooks" /></p>
      {!data.available ? <p role="status">Outbound webhooks are off: the server's operator has not named any allowed host (REPOMEMO_OUTBOUND_HOSTS).</p> : null}
      {data.endpoints.length ? <ul>{data.endpoints.map((endpoint) => (
        <li key={endpoint.id}>
          <strong>{endpoint.name}</strong> <span className="shared-muted-copy">{endpoint.url}. {endpoint.enabled ? "On" : "Off"}. Events: {endpoint.events.map(eventLabel).join(", ") || "none"}.{endpoint.last_delivered_at ? ` Last delivered ${formatTime(endpoint.last_delivered_at)}.` : ""}</span>
          <Button disabled={busy} onClick={() => void attempt(async () => { await updateSharedOutboundEndpoint(accessToken, endpoint.id, { enabled: !endpoint.enabled }); }, "That could not be changed.")} type="button" variant="secondary">{endpoint.enabled ? "Turn off" : "Turn on"}</Button>
          <Button disabled={busy || !endpoint.enabled} onClick={() => void test(endpoint.id)} type="button" variant="secondary">Send a test</Button>
          <Button disabled={busy} onClick={() => void showDeliveries(endpoint.id)} type="button" variant="secondary">Deliveries</Button>
          <Button disabled={busy} onClick={() => void rotate(endpoint.id, endpoint.name)} type="button" variant="secondary">Replace secret</Button>
          <Button disabled={busy} onClick={() => void remove(endpoint.id, endpoint.name)} type="button" variant="secondary">Remove</Button>
          {openId === endpoint.id ? (deliveries.length ? <ul>{deliveries.map((delivery) => <li key={delivery.id}>{formatTime(delivery.created_at)} {eventLabel(delivery.event_type)}: {deliveryWords(delivery)}.</li>)}</ul> : <p className="shared-muted-copy">No deliveries yet.</p>) : null}
        </li>
      ))}</ul> : <p className="shared-muted-copy">No endpoints yet.</p>}
      {data.available ? (
        <div className="shared-task-label-edit">
          <Field label="Name"><Input maxLength={SHORT_NAME_CHARS} onChange={(event) => setName(event.target.value)} value={name} /></Field>
          <Field label="Address (https, on the allowed list)"><Input onChange={(event) => setUrl(event.target.value)} placeholder="https://hooks.example.com/repomemo" value={url} /></Field>
          <fieldset><legend>Events</legend><Checkbox checked={events.length === data.events.length} label="All of them, to follow the whole workspace" onCheckedChange={(checked) => setEvents(checked ? data.events : [])} />{data.events.map((event) => <Checkbox checked={events.includes(event)} key={event} label={eventLabel(event)} onCheckedChange={(checked) => setEvents(checked ? [...events, event] : events.filter((entry) => entry !== event))} />)}</fieldset>
          <Button busy={busy} disabled={!name.trim() || !url.trim() || events.length === 0} onClick={() => void add()} type="button" variant="main">Add endpoint</Button>
        </div>
      ) : null}
      {secret ? <SecretDialog description="Use it to check the signature of each delivery." onClose={() => setSecret(null)} title={secret.title} value={secret.value} /> : null}
    </section>
  );
}
