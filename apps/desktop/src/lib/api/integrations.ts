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
