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
| [`file.created`](#filecreated) | A file was added |
| [`file.updated`](#fileupdated) | A file was changed |
| [`file.deleted`](#filedeleted) | A file was deleted |
| [`memory_card.created`](#memory_cardcreated) | A memory card was added |
| [`memory_card.updated`](#memory_cardupdated) | A memory card was changed |
| [`memory_card.deleted`](#memory_carddeleted) | A memory card was deleted |
| [`decision.updated`](#decisionupdated) | The status, the date or the deciders of a decision were set |
| [`project.created`](#projectcreated) | A project was added |
| [`project.updated`](#projectupdated) | A project, one of its milestones or its updates changed, or it was archived or restored |
| [`task.created`](#taskcreated) | A task was added |
| [`task.updated`](#taskupdated) | A task was changed |
| [`task.deleted`](#taskdeleted) | A task was deleted |
| [`comment.created`](#commentcreated) | A comment was added |
| [`comment.updated`](#commentupdated) | A comment was changed |
| [`comment.deleted`](#commentdeleted) | A comment was deleted |
| [`repository.synced`](#repositorysynced) | The files of a linked repository were brought up to date; [changes since](API.md) says which |
| [`repository.sync_failed`](#repositorysync_failed) | The files of a linked repository could not be brought up to date |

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

## file.created

A file was added.

| Field of `data` | What it is |
|---|---|
| `id` | The file; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "file.created",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "evidence_uploaded",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## file.updated

A file was changed.

| Field of `data` | What it is |
|---|---|
| `id` | The file; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "file.updated",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "artifact_updated",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## file.deleted

A file was deleted.

| Field of `data` | What it is |
|---|---|
| `id` | The file; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "file.deleted",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "artifact_deleted",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## memory_card.created

A memory card was added.

| Field of `data` | What it is |
|---|---|
| `id` | The memory card; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "memory_card.created",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "memory_created",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## memory_card.updated

A memory card was changed.

| Field of `data` | What it is |
|---|---|
| `id` | The memory card; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "memory_card.updated",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "memory_updated",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## memory_card.deleted

A memory card was deleted.

| Field of `data` | What it is |
|---|---|
| `id` | The memory card; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "memory_card.deleted",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "memory_deleted",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## decision.updated

The status, the date or the deciders of a decision were set.

| Field of `data` | What it is |
|---|---|
| `id` | The file that holds the decision |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "decision.updated",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "decision_set",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## project.created

A project was added.

| Field of `data` | What it is |
|---|---|
| `id` | The project; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "project.created",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "project_created",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## project.updated

A project, one of its milestones or its updates changed, or it was archived or restored.

| Field of `data` | What it is |
|---|---|
| `id` | The project; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "project.updated",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "milestone_completed",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## task.created

A task was added.

| Field of `data` | What it is |
|---|---|
| `id` | The task; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "task.created",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "task_created",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## task.updated

A task was changed.

| Field of `data` | What it is |
|---|---|
| `id` | The task; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "task.updated",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "task_updated",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## task.deleted

A task was deleted.

| Field of `data` | What it is |
|---|---|
| `id` | The task; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "task.deleted",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "task_deleted",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## comment.created

A comment was added.

| Field of `data` | What it is |
|---|---|
| `on` | `file` or `task`: what the comment is on |
| `on_id` | That file or task |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "comment.created",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "on": "task",
    "on_id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "task_commented",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## comment.updated

A comment was changed.

| Field of `data` | What it is |
|---|---|
| `on` | `file` or `task`: what the comment is on |
| `on_id` | That file or task |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "comment.updated",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "on": "task",
    "on_id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "comment_updated",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## comment.deleted

A comment was deleted.

| Field of `data` | What it is |
|---|---|
| `on` | `file` or `task`: what the comment is on |
| `on_id` | That file or task |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "comment.deleted",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "on": "task",
    "on_id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "comment_deleted",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## repository.synced

The files of a linked repository were brought up to date; [changes since](API.md) says which.

| Field of `data` | What it is |
|---|---|
| `id` | The repository; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "repository.synced",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "repository_synced",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```

## repository.sync_failed

The files of a linked repository could not be brought up to date.

| Field of `data` | What it is |
|---|---|
| `id` | The repository; `null` when several changed at once |
| `action` | What was done, as the activity log names it |
| `actor_user_id` | Who did it; `null` for the server itself |

```json
{
  "id": "evt_3f2b8c1d9e4a4f6c8b7a6d5e4f3c2b1a",
  "type": "repository.sync_failed",
  "created_at": "2027-01-15T09:30:00.000000+00:00",
  "workspace_id": "0f8fad5b-d9cb-469f-a165-70867728950e",
  "data": {
    "id": "9b2d1f64-3c5a-4e8b-8f10-6d7e5c4b3a21",
    "action": "repository_sync_failed",
    "actor_user_id": "1c9e6679-7425-40de-944b-e07fc1f90ae7"
  }
}
```
