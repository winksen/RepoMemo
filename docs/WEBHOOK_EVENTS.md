# Webhook events

<!-- Written by scripts/build-webhook-events.mjs from crates/storage/src/outbound_events.rs. Change that table, not this page. -->

What each event of an outbound webhook says. How to add an endpoint is in the [user guide](USER_GUIDE.md#outbound-webhooks).

Every event is a `POST` with the same envelope: `id` (the same on every attempt, so a receiver can drop a repeat), `type`, `created_at`, `workspace_id` and `data`. Events carry identifiers and counts, never titles or text: read the thing itself through the [API](API.md) with a token.

Check the signature before you read the body: `X-RepoMemo-Signature` is `v1=` and the HMAC-SHA256, in hexadecimal, of `{X-RepoMemo-Timestamp}.{body}` with the endpoint's secret. Treat an event or a field you do not know as nothing to do: a release may add some.

| Event | Sent when |
|---|---|
| [`ping`](#ping) | Somebody pressed *Send a test* on the endpoint |
| [`connector.sync_completed`](#connectorsync_completed) | A connector finished copying from its tracker or drive |
| [`connector.sync_failed`](#connectorsync_failed) | A connector could not finish copying |
| [`connector.quarantined`](#connectorquarantined) | A connector lost its access, so what it copied is held back |
| [`connector.released`](#connectorreleased) | An administrator let what a connector copied be read again |

## ping

Somebody pressed *Send a test* on the endpoint.

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "ping",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {}
}
```

## connector.sync_completed

A connector finished copying from its tracker or drive.

| Field of `data` | What it is |
|---|---|
| `connector_id` | The connector |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "connector.sync_completed",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "connector_id": "5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d"
  }
}
```

## connector.sync_failed

A connector could not finish copying.

| Field of `data` | What it is |
|---|---|
| `connector_id` | The connector |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "connector.sync_failed",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "connector_id": "5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d"
  }
}
```

## connector.quarantined

A connector lost its access, so what it copied is held back.

| Field of `data` | What it is |
|---|---|
| `connector_id` | The connector |
| `reason` | `access_revoked`, `access_denied` or `not_found` |
| `items` | How many items are held back |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "connector.quarantined",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "connector_id": "5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d",
    "reason": "access_denied",
    "items": 42
  }
}
```

## connector.released

An administrator let what a connector copied be read again.

| Field of `data` | What it is |
|---|---|
| `connector_id` | The connector |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "connector.released",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "connector_id": "5b0c2f8e-0c1d-4f0e-9a55-0f7d9a1c2b3d"
  }
}
```
