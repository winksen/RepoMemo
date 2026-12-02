// Integrations an administrator sets up for a workspace: signed outbound webhooks (V0.8.4), chat destinations (V0.8.9), imports
// (V0.8.11, V0.8.12), the AI limit (V0.8.13) and publications (V0.8.15 to V0.8.18).

import { request } from "./core";

/** A system of the administrator's own that receives signed events. Events carry identifiers and counts, never titles or text. */
export interface OutboundEndpoint {
  id: string;
  workspace_id: string;
  name: string;
  url: string;
  events: string[];
  enabled: boolean;
  created_at: string;
  updated_at: string;
  last_delivered_at: string | null;
}

export interface OutboundEndpoints {
  endpoints: OutboundEndpoint[];
  /** The events an endpoint may subscribe to. */
  events: string[];
  /** False until the server's operator names the allowed hosts: nothing can be added or sent. */
  available: boolean;
}

/** One event for one endpoint; the event id is the same on every attempt, so a receiver can drop a duplicate. */
export interface OutboundDelivery {
  id: string;
  event_id: string;
  event_type: string;
  /** `pending`, `delivered`, `failed` (attempts used up) or `cancelled`. */
  status: "pending" | "delivered" | "failed" | "cancelled";
  attempts: number;
  next_attempt_at: string | null;
  last_status_code: number | null;
  last_error: string | null;
  created_at: string;
  delivered_at: string | null;
}

export function listSharedOutboundEndpoints(accessToken: string, workspaceId: string): Promise<OutboundEndpoints> {
  return request<OutboundEndpoints>(`/v1/workspaces/${workspaceId}/outbound-endpoints`, {}, accessToken);
}

/** Adds an endpoint; its signing secret comes back once. */
export function createSharedOutboundEndpoint(accessToken: string, workspaceId: string, input: { name: string; url: string; events: string[] }): Promise<{ endpoint: OutboundEndpoint; secret: string }> {
  return request<{ endpoint: OutboundEndpoint; secret: string }>(`/v1/workspaces/${workspaceId}/outbound-endpoints`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

/** Renames an endpoint, changes its events or turns it off and on; turning it off stops everything still queued for it. */
export function updateSharedOutboundEndpoint(accessToken: string, endpointId: string, input: { name?: string; events?: string[]; enabled?: boolean }): Promise<OutboundEndpoint> {
  return request<OutboundEndpoint>(`/v1/outbound-endpoints/${endpointId}`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function deleteSharedOutboundEndpoint(accessToken: string, endpointId: string): Promise<void> {
  return request<void>(`/v1/outbound-endpoints/${endpointId}`, { method: "DELETE" }, accessToken);
}

/** Replaces the signing secret; the new one comes back once. */
export function rotateSharedOutboundSecret(accessToken: string, endpointId: string): Promise<{ secret: string }> {
  return request<{ secret: string }>(`/v1/outbound-endpoints/${endpointId}/secret`, { method: "POST" }, accessToken);
}

export function listSharedOutboundDeliveries(accessToken: string, endpointId: string): Promise<OutboundDelivery[]> {
  return request<OutboundDelivery[]>(`/v1/outbound-endpoints/${endpointId}/deliveries?limit=50`, {}, accessToken);
}

/** Queues one test event carrying no workspace content. */
export function testSharedOutboundEndpoint(accessToken: string, endpointId: string): Promise<{ event_id: string }> {
  return request<{ event_id: string }>(`/v1/outbound-endpoints/${endpointId}/test`, { method: "POST" }, accessToken);
}

/** What a tracker says about a mirrored issue or pull request. The tracker owns `state`: nothing here edits it. */
export interface RemoteItemInfo {
  provider: string;
  source_id: string;
  source_name: string;
  /** `open`, `closed` or `merged`, as of `synced_at`. */
  state: string;
  url: string | null;
  synced_at: string;
}

/** A local task that follows a mirrored item up; its status is the person's own and never changes the tracker's. */
export interface FollowUpTaskView {
  task_id: string;
  key: string;
  title: string;
  status: string;
  assignee_name: string | null;
  project_id: string | null;
  project_name: string | null;
  created_at: string;
}

export interface ItemFollowUps {
  artifact_id: string;
  remote: RemoteItemInfo;
  tasks: FollowUpTaskView[];
  projects: Array<{ project_id: string; name: string; status: string }>;
}

/** Both directions of a mirrored item's links; fails for a file that is not a tracker item. */
export function getSharedItemFollowUps(accessToken: string, artifactId: string): Promise<ItemFollowUps> {
  return request<ItemFollowUps>(`/v1/artifacts/${artifactId}/follow-ups`, {}, accessToken);
}

/** Makes a local task that cites the item. A second open one for the same item needs `allowAnother`. */
export function createSharedFollowUp(accessToken: string, artifactId: string, input: { title?: string; allowAnother?: boolean }): Promise<{ id: string; key: string; title: string }> {
  return request<{ id: string; key: string; title: string }>(`/v1/artifacts/${artifactId}/follow-up`, { method: "POST", body: JSON.stringify({ title: input.title || undefined, allow_another: input.allowAnother ?? false }) }, accessToken);
}

/** A Slack channel that receives a daily digest: a count and a link, never a title, an excerpt or a name. */
export interface ChatDestination {
  id: string;
  workspace_id: string;
  provider: string;
  name: string;
  /** The address's host only; the address itself is sealed and never shown again. */
  host: string;
  /** `review` (items past their review date) and `projects` (open tasks past their due date). */
  digests: string[];
  enabled: boolean;
  created_at: string;
  last_sent_at: string | null;
  last_error: string | null;
}

export interface ChatDestinations {
  destinations: ChatDestination[];
  digests: string[];
  /** False until the server's operator names `hooks.slack.com` among the allowed hosts. */
  available: boolean;
}

export function listSharedChatDestinations(accessToken: string, workspaceId: string): Promise<ChatDestinations> {
  return request<ChatDestinations>(`/v1/workspaces/${workspaceId}/chat-destinations`, {}, accessToken);
}

/** Adds a Slack channel by its incoming-webhook address, which is kept sealed. */
export function createSharedChatDestination(accessToken: string, workspaceId: string, input: { name: string; url: string; digests: string[] }): Promise<ChatDestination> {
  return request<ChatDestination>(`/v1/workspaces/${workspaceId}/chat-destinations`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

/** Renames it, chooses its digests or turns it off and on. */
export function updateSharedChatDestination(accessToken: string, destinationId: string, input: { name?: string; digests?: string[]; enabled?: boolean }): Promise<ChatDestination> {
  return request<ChatDestination>(`/v1/chat-destinations/${destinationId}`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function deleteSharedChatDestination(accessToken: string, destinationId: string): Promise<void> {
  return request<void>(`/v1/chat-destinations/${destinationId}`, { method: "DELETE" }, accessToken);
}

/** Sends a short test message with no workspace content. */
export function testSharedChatDestination(accessToken: string, destinationId: string): Promise<{ delivered: boolean; error: string | null }> {
  return request<{ delivered: boolean; error: string | null }>(`/v1/chat-destinations/${destinationId}/test`, { method: "POST" }, accessToken);
}

/** Sends the digests now; one already sent today, or with nothing to report, is not sent again. */
export function sendSharedChatDigest(accessToken: string, destinationId: string): Promise<{ sent: string[] }> {
  return request<{ sent: string[] }>(`/v1/chat-destinations/${destinationId}/digest`, { method: "POST" }, accessToken);
}

/** One file of a folder or an export: its path inside it, and its text (Markdown, text, HTML) or its bytes as base64 (png, jpg, gif, webp, pdf). */
export interface ImportFileInput {
  path: string;
  text?: string;
  base64?: string;
}

export interface ImportEntryView {
  path: string;
  /** `markdown`, `text`, `attachment` or `unsupported`. */
  kind: string;
  /** `create`, `replace`, `unchanged` or `skip`. */
  action: "create" | "replace" | "unchanged" | "skip";
  problems: string[];
  broken_links: string[];
  artifact_id: string | null;
}

export interface ImportReportView {
  source_key: string;
  dry_run: boolean;
  committed: boolean;
  files: number;
  create: number;
  replace: number;
  unchanged: number;
  skipped: number;
  folders: number;
  links_resolved: number;
  links_broken: number;
  /** What the caller should know that is not one file's problem: macros that did not translate, restrictions. */
  notes: string[];
  entries: ImportEntryView[];
}

/** Brings a folder of notes in. A dry run (the default) writes nothing; sending the same `sourceKey` again updates instead of duplicating. */
export function importSharedDirectory(accessToken: string, workspaceId: string, input: { sourceKey: string; files: ImportFileInput[]; dryRun: boolean; skipInvalid: boolean }): Promise<ImportReportView> {
  return request<ImportReportView>(`/v1/workspaces/${workspaceId}/imports/directory`, {
    method: "POST",
    body: JSON.stringify({ source_key: input.sourceKey, files: input.files, dry_run: input.dryRun, skip_invalid: input.skipInvalid }),
  }, accessToken);
}

/** Brings in a space exported from Confluence as HTML. An HTML export carries no page restrictions, so committing needs `acknowledgeRestrictions`. */
export function importSharedConfluence(accessToken: string, workspaceId: string, input: { sourceKey: string; spaceKey: string; files: ImportFileInput[]; dryRun: boolean; skipInvalid: boolean; acknowledgeRestrictions: boolean }): Promise<ImportReportView> {
  return request<ImportReportView>(`/v1/workspaces/${workspaceId}/imports/confluence`, {
    method: "POST",
    body: JSON.stringify({ source_key: input.sourceKey, space_key: input.spaceKey, files: input.files, dry_run: input.dryRun, skip_invalid: input.skipInvalid, acknowledge_restrictions: input.acknowledgeRestrictions }),
  }, accessToken);
}

export interface AiKindUsage { kind: string; calls: number; refused: number }
export interface AiDayUsage { day: string; calls: number; refused: number; kinds: AiKindUsage[] }

/** What a workspace spent on AI calls the server makes on its own (embedding, image description), by day and kind, and its daily limit. */
export interface AiUsage {
  /** Calls a day; 0 is no limit. */
  limit: number;
  /** `workspace` (set here), `server` (the default) or `none`. */
  limit_source: "workspace" | "server" | "none";
  spent_today: number;
  refused_today: number;
  remaining: number | null;
  days: AiDayUsage[];
  stored: { files: number; passages: number; vectors: number };
  providers: Array<{ name: string; purpose: string; enabled: boolean }>;
  text_available: boolean;
  embedding_available: boolean;
  vision_available: boolean;
  /** What still works and what stops when AI is off, over its limit or failing. */
  when_unavailable: string;
}

export function getSharedAiUsage(accessToken: string, workspaceId: string, days = 30): Promise<AiUsage> {
  return request<AiUsage>(`/v1/workspaces/${workspaceId}/ai-usage?days=${days}`, {}, accessToken);
}

/** Sets the workspace's daily limit: a number of calls, 0 for no limit, or null to follow the server's default again. It applies at once. */
export function setSharedAiLimit(accessToken: string, workspaceId: string, dailyCalls: number | null): Promise<{ daily_calls: number | null }> {
  return request<{ daily_calls: number | null }>(`/v1/workspaces/${workspaceId}/ai-limit`, { method: "PUT", body: JSON.stringify({ daily_calls: dailyCalls }) }, accessToken);
}

/** The text a snapshot would hold, and what was taken out, so nothing disappears silently. Send `review_token` back to publish exactly this text. */
export interface PublicationPreview {
  title: string;
  body_markdown: string;
  removed: string[];
  review_token: string;
}

export interface PublicationView {
  id: string;
  workspace_id: string;
  /** The address of its public page: `/public/p/{slug}`. */
  slug: string;
  title: string;
  /** `published`, `withdrawn` or `stale` (its source lost access; it is not served until published again). */
  status: "published" | "withdrawn" | "stale";
  version: number;
  source_artifact_id: string | null;
  published_at: string;
  updated_at: string;
  /** How the private original stands against the snapshot: `current`, `original_changed` or `source_removed`. */
  original: "current" | "original_changed" | "source_removed";
}

export interface PublicPreview {
  status: string;
  version: number;
  /** Whether a reader is served the page now. */
  served: boolean;
  title: string | null;
  body_markdown: string | null;
  /** How long a shared cache may keep a page: how soon a withdrawal is seen everywhere. */
  cache_seconds: number;
}

/** The snapshot a file would become: its text with images, raw HTML, comments and every non-https link taken out. */
export function previewSharedPublication(accessToken: string, artifactId: string): Promise<PublicationPreview> {
  return request<PublicationPreview>(`/v1/artifacts/${artifactId}/publication-preview`, { method: "POST" }, accessToken);
}

/** Publishes exactly the previewed text, under a title; it is a copy, so changing the original changes nothing public. */
export function publishSharedArtifact(accessToken: string, artifactId: string, input: { reviewToken: string; title?: string }): Promise<PublicationView> {
  return request<PublicationView>(`/v1/artifacts/${artifactId}/publication`, { method: "POST", body: JSON.stringify({ review_token: input.reviewToken, title: input.title || undefined }) }, accessToken);
}

export function listSharedPublications(accessToken: string, workspaceId: string): Promise<PublicationView[]> {
  return request<PublicationView[]>(`/v1/workspaces/${workspaceId}/publications`, {}, accessToken);
}

/** What a reader is served now: the snapshot while it is published, nothing once it is withdrawn or stale. */
export function getSharedPublicPreview(accessToken: string, publicationId: string): Promise<PublicPreview> {
  return request<PublicPreview>(`/v1/publications/${publicationId}/public-preview`, {}, accessToken);
}

/** Takes the page down; the record stays. */
export function withdrawSharedPublication(accessToken: string, publicationId: string): Promise<PublicationView> {
  return request<PublicationView>(`/v1/publications/${publicationId}/withdraw`, { method: "POST" }, accessToken);
}

/** Replaces the text with the original as it is now (after a fresh preview) and makes the page live again. */
export function republishSharedPublication(accessToken: string, publicationId: string, input: { reviewToken: string; title?: string }): Promise<PublicationView> {
  return request<PublicationView>(`/v1/publications/${publicationId}/republish`, { method: "POST", body: JSON.stringify({ review_token: input.reviewToken, title: input.title || undefined }) }, accessToken);
}
