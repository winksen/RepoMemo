// Connectors and webhook deliveries.

import type {
  ConnectorAccessCheck,
  ConnectorSource,
  IndexingJobStatus,
} from "../../types";
import { request } from "./core";

export function listSharedConnectors(accessToken: string, workspaceId: string): Promise<{ connectors: ConnectorSource[] }> {
  return request(`/v1/workspaces/${workspaceId}/connectors`, {}, accessToken);
}

export function checkSharedConnector(accessToken: string, workspaceId: string, input: { link: string; provider?: string; token?: string }): Promise<ConnectorAccessCheck> {
  return request<ConnectorAccessCheck>(`/v1/workspaces/${workspaceId}/connectors/check`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function connectSharedConnector(accessToken: string, workspaceId: string, input: { link: string; provider?: string; name?: string; token?: string; approve_sharing?: boolean }): Promise<{ connector: ConnectorSource; job: IndexingJobStatus | null }> {
  return request(`/v1/workspaces/${workspaceId}/connectors`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function releaseSharedConnector(accessToken: string, connectorId: string): Promise<ConnectorSource> {
  return request(`/v1/connectors/${connectorId}/release`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

export function syncSharedConnector(accessToken: string, connectorId: string): Promise<{ connector: ConnectorSource; job: IndexingJobStatus | null }> {
  return request(`/v1/connectors/${connectorId}/sync`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

export function setSharedConnectorToken(accessToken: string, connectorId: string, token: string): Promise<ConnectorSource> {
  return request<ConnectorSource>(`/v1/connectors/${connectorId}/token`, { method: "PUT", body: JSON.stringify({ token }) }, accessToken);
}

/** The secret is returned once, when the webhook is made or renewed. */
export function createSharedConnectorWebhook(accessToken: string, connectorId: string): Promise<{ secret: string; path: string; url: string | null }> {
  return request(`/v1/connectors/${connectorId}/webhook`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

/** The connectors and the repositories whose webhooks keep a list of the calls they received (V0.3.22). */
export type WebhookSourceKind = "connectors" | "repositories";

export function listSharedWebhookDeliveries(accessToken: string, kind: WebhookSourceKind, sourceId: string): Promise<import("../../types").WebhookDelivery[]> {
  return request(`/v1/${kind === "connectors" ? "connectors" : "repositories"}/${sourceId}/webhook/deliveries`, {}, accessToken);
}

/** Asks for the sync a call asked for once more; the answer says whether it was queued and keeps the new call. */
export function resendSharedWebhookDelivery(accessToken: string, kind: WebhookSourceKind, sourceId: string, deliveryId: string): Promise<{ queued: boolean; note: string; delivery: import("../../types").WebhookDelivery }> {
  return request(`/v1/${kind === "connectors" ? "connectors" : "repositories"}/${sourceId}/webhook/deliveries/${deliveryId}/resend`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

export function deleteSharedConnectorWebhook(accessToken: string, connectorId: string): Promise<void> {
  return request<void>(`/v1/connectors/${connectorId}/webhook`, { method: "DELETE" }, accessToken);
}

export function deleteSharedConnector(accessToken: string, connectorId: string): Promise<void> {
  return request<void>(`/v1/connectors/${connectorId}`, { method: "DELETE" }, accessToken);
}
