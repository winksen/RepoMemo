"""The RepoMemo API for Python 3.9 and later: the public routes, with the standard library only.

Written by scripts/build-api-clients.mjs from docs/api/openapi.json; do not edit. How to use it: docs/API.md.
"""

import json
import urllib.error
import urllib.parse
import urllib.request


class RepoMemoError(Exception):
    """The server refused the request: `code` is stable, the message is for a person."""

    def __init__(self, status, code, message):
        super().__init__(message)
        self.status = status
        self.code = code


def _part(value):
    return urllib.parse.quote(str(value), safe="")


def _text(value):
    return str(value).lower() if isinstance(value, bool) else str(value)


class RepoMemo:
    """`url` is the server's address; `token` a personal access token (`rmp_...`)."""

    def __init__(self, url, token, timeout=60):
        self.url = url.rstrip("/")
        self.token = token
        self.timeout = timeout

    def _call(self, method, path, query, body, headers):
        query = urllib.parse.urlencode({name: _text(value) for name, value in query.items() if value is not None})
        raw = isinstance(body, (bytes, bytearray))
        request = urllib.request.Request(
            self.url + path + ("?" + query if query else ""),
            data=None if body is None else bytes(body) if raw else json.dumps(body).encode(),
            method=method,
            headers={name: value for name, value in (headers or {}).items() if value is not None},
        )
        # Not sent on to where a redirect leads.
        request.add_unredirected_header("Authorization", "Bearer " + self.token)
        if body is not None:
            request.add_header("Content-Type", "application/octet-stream" if raw else "application/json")
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as response:
                answer = response.read()
                is_json = response.headers.get_content_type() == "application/json"
                return (json.loads(answer) if is_json and answer else answer or None), response.headers.get("X-Next-Cursor")
        except urllib.error.HTTPError as failure:
            try:
                error = json.loads(failure.read())["error"]
                code, message = error["code"], error["message"]
            except (ValueError, KeyError, TypeError):
                code, message = "unknown", failure.reason
            raise RepoMemoError(failure.code, code, message) from None

    def _each(self, method, path, query, body, headers):
        query = {**query, "limit": 100}
        while True:
            entries, cursor = self._call(method, path, query, body, headers)
            yield from entries
            if not cursor:
                return
            query["cursor"] = cursor

    def accept_invitation(self, body, *, headers=None):
        """Joins the invitation's organization or workspace as the signed-in user, whose email must be the invited one. POST /v1/invitations/accept
        body: token
        """
        return self._call("POST", f"/v1/invitations/accept", {}, body, headers)[0]

    def add_project_reference(self, project_id, body, *, idempotency_key=None, headers=None):
        """Add project reference. POST /v1/projects/{project_id}/references
        body: kind, target_id, note?
        """
        return self._call("POST", f"/v1/projects/{_part(project_id)}/references", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def add_search_check(self, workspace_id, body, *, headers=None):
        """Keeps a question, and answers with all of them. POST /v1/workspaces/{workspace_id}/search-checks
        body: query, artifact_id
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search-checks", {}, body, headers)[0]

    def add_search_pin(self, workspace_id, body, *, headers=None):
        """Add search pin. POST /v1/workspaces/{workspace_id}/search-pins
        body: query, artifact_id?, memory_card_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search-pins", {}, body, headers)[0]

    def add_task_comment(self, task_id, body, *, idempotency_key=None, headers=None):
        """Add task comment. POST /v1/tasks/{task_id}/comments
        body: body
        """
        return self._call("POST", f"/v1/tasks/{_part(task_id)}/comments", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def add_task_dependency(self, task_id, body, *, idempotency_key=None, headers=None):
        """Add task dependency. POST /v1/tasks/{task_id}/dependencies
        body: blocker_task_id?, blocked_task_id?
        """
        return self._call("POST", f"/v1/tasks/{_part(task_id)}/dependencies", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def add_task_reference(self, task_id, body, *, idempotency_key=None, headers=None):
        """Add task reference. POST /v1/tasks/{task_id}/references
        body: kind, target_id, note?
        """
        return self._call("POST", f"/v1/tasks/{_part(task_id)}/references", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def add_typed_link(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """States a typed link between two files or memory cards of the workspace (V0.11.296). POST /v1/workspaces/{workspace_id}/typed-links
        body: from_kind, from_id, to_kind, to_id, relation
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/typed-links", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def admin_reset(self, user_id, *, headers=None):
        """A system administrator removes someone's second factor (a lost device with no recovery code left) and ends their sessions. POST /v1/system/users/{user_id}/mfa-reset"""
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/mfa-reset", {}, None, headers)[0]

    def admin_revoke_token(self, token_id, *, headers=None):
        """An administrator ends any token; the owner is told nothing is wrong with their account, the audit trail records it. DELETE /v1/system/tokens/{token_id}"""
        return self._call("DELETE", f"/v1/system/tokens/{_part(token_id)}", {}, None, headers)[0]

    def anonymize_user(self, user_id, body, *, headers=None):
        """Removes the personal data of a deactivated account for good: its address, name, password, picture, memberships, notices and conversations. POST /v1/system/users/{user_id}/anonymize
        body: confirm
        """
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/anonymize", {}, body, headers)[0]

    def apply_health_action(self, workspace_id, body, *, headers=None):
        """Apply health action. POST /v1/workspaces/{workspace_id}/health/actions
        body: fingerprint, action, keep_artifact_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/health/actions", {}, body, headers)[0]

    def approvals_approve(self, card_id, body, *, headers=None):
        """Approve. POST /v1/memory-cards/{card_id}/approval
        body: revision, note?
        """
        return self._call("POST", f"/v1/memory-cards/{_part(card_id)}/approval", {}, body, headers)[0]

    def approvals_status(self, card_id, *, headers=None):
        """Status. GET /v1/memory-cards/{card_id}/approval"""
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}/approval", {}, None, headers)[0]

    def approvals_withdraw(self, card_id, *, headers=None):
        """Withdraws the approval of the newest revision. DELETE /v1/memory-cards/{card_id}/approval"""
        return self._call("DELETE", f"/v1/memory-cards/{_part(card_id)}/approval", {}, None, headers)[0]

    def approve_glossary_term(self, workspace_id, term_id, *, headers=None):
        """Approve glossary term. POST /v1/workspaces/{workspace_id}/glossary/{term_id}/approve"""
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/glossary/{_part(term_id)}/approve", {}, None, headers)[0]

    def archive_project(self, project_id, *, headers=None):
        """Archive project. POST /v1/projects/{project_id}/archive"""
        return self._call("POST", f"/v1/projects/{_part(project_id)}/archive", {}, None, headers)[0]

    def artifact_document_preview(self, artifact_id, *, headers=None):
        """Artifact document preview. GET /v1/artifacts/{artifact_id}/document-preview"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/document-preview", {}, None, headers)[0]

    def artifact_table_rows(self, artifact_id, *, sheet=None, offset=None, sort=None, descending=None, filter=None, headers=None):
        """Artifact table rows. GET /v1/artifacts/{artifact_id}/table-rows"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/table-rows", {"sheet": sheet, "offset": offset, "sort": sort, "descending": descending, "filter": filter}, None, headers)[0]

    def ask_workspace(self, workspace_id, body, *, headers=None):
        """Ask workspace. POST /v1/workspaces/{workspace_id}/ask
        body: question, limit?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/ask", {}, body, headers)[0]

    def audit_events(self, *, limit=None, headers=None):
        """Audit events. GET /v1/system/audit"""
        return self._call("GET", f"/v1/system/audit", {"limit": limit}, None, headers)[0]

    def backup_create(self, *, headers=None):
        """Create. POST /v1/system/backups"""
        return self._call("POST", f"/v1/system/backups", {}, None, headers)[0]

    def backup_delete(self, name, *, headers=None):
        """Delete. DELETE /v1/system/backups/{name}"""
        return self._call("DELETE", f"/v1/system/backups/{_part(name)}", {}, None, headers)[0]

    def backup_list(self, *, headers=None):
        """List. GET /v1/system/backups"""
        return self._call("GET", f"/v1/system/backups", {}, None, headers)[0]

    def backup_reseal(self, name, *, headers=None):
        """Seals a backup that the previous key made again with the current key. POST /v1/system/backups/{name}/reseal"""
        return self._call("POST", f"/v1/system/backups/{_part(name)}/reseal", {}, None, headers)[0]

    def backup_restore(self, name, body, *, headers=None):
        """Restore. POST /v1/system/backups/{name}/restore
        body: environment, database_url?
        """
        return self._call("POST", f"/v1/system/backups/{_part(name)}/restore", {}, body, headers)[0]

    def begin_upload(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Begin upload. POST /v1/workspaces/{workspace_id}/uploads
        body: filename, size_bytes, folder_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/uploads", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def bring_back_review_item(self, workspace_id, *, kind=None, id=None, headers=None):
        """Brings a snoozed item back to the caller's list now. DELETE /v1/workspaces/{workspace_id}/review/snoozes"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/review/snoozes", {"kind": kind, "id": id}, None, headers)[0]

    def bulk_artifacts(self, workspace_id, body, *, headers=None):
        """Moves, deletes or changes the evidence state of many files at once. POST /v1/workspaces/{workspace_id}/artifacts/bulk
        body: action, artifact_ids, folder_id?, status?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/artifacts/bulk", {}, body, headers)[0]

    def bulk_read(self, workspace_id, body, *, headers=None):
        """Reads up to 200 files, memory cards and tasks of a workspace by their ids. POST /v1/workspaces/{workspace_id}/bulk-read
        body: files?, memory_cards?, tasks?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/bulk-read", {}, body, headers)[0]

    def bulk_update_tasks(self, workspace_id, body, *, headers=None):
        """Bulk update tasks. POST /v1/workspaces/{workspace_id}/tasks/bulk
        body: task_ids, changes, expected_versions?, dry_run?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/tasks/bulk", {}, body, headers)[0]

    def cancel_job(self, job_id, *, headers=None):
        """Cancel job. POST /v1/jobs/{job_id}/cancel"""
        return self._call("POST", f"/v1/jobs/{_part(job_id)}/cancel", {}, None, headers)[0]

    def cancel_upload(self, workspace_id, upload_id, *, headers=None):
        """Cancel upload. DELETE /v1/workspaces/{workspace_id}/uploads/{upload_id}"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/uploads/{_part(upload_id)}", {}, None, headers)[0]

    def card_changes(self, card_id, *, headers=None):
        """What changed behind a card's 'needs review' flag (V0.6.9): for each reason, the earlier and current text of the cited file when an earlier version is kept, otherwise a plain statement of why it cannot be shown. GET /v1/memory-cards/{card_id}/changes"""
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}/changes", {}, None, headers)[0]

    def change_artifact(self, artifact_id, body, *, headers=None):
        """Renames a file, moves it to a folder, or both. PATCH /v1/artifacts/{artifact_id}
        body: title?, folder_id?
        """
        return self._call("PATCH", f"/v1/artifacts/{_part(artifact_id)}", {}, body, headers)[0]

    def change_memory_card(self, card_id, body, *, headers=None):
        """Changes the fields sent of a memory card and keeps the others, its evidence too unless `citations` is sent. PATCH /v1/memory-cards/{card_id}
        body: title?, body_markdown?, source?, confidence?, citations?, expected_revision?
        """
        return self._call("PATCH", f"/v1/memory-cards/{_part(card_id)}", {}, body, headers)[0]

    def change_project(self, project_id, body, *, headers=None):
        """Changes the fields sent of a project and keeps the others. PATCH /v1/projects/{project_id}
        body: name?, goal?, status?, owner_user_id?, target_date?
        """
        return self._call("PATCH", f"/v1/projects/{_part(project_id)}", {}, body, headers)[0]

    def change_task(self, task_id, body, *, headers=None):
        """Changes the fields sent of a task and keeps the others. PATCH /v1/tasks/{task_id}
        body: title?, description?, status?, state_id?, priority?, assignee_user_id?, artifact_id?, project_id?, milestone_id?, parent_task_id?, expected_version?, references?, due_at?
        """
        return self._call("PATCH", f"/v1/tasks/{_part(task_id)}", {}, body, headers)[0]

    def check_connector(self, workspace_id, body, *, headers=None):
        """Check connector. POST /v1/workspaces/{workspace_id}/connectors/check
        body: link, provider?, name?, token?, approve_sharing?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/connectors/check", {}, body, headers)[0]

    def check_repository(self, workspace_id, body, *, headers=None):
        """Tells an administrator whether the server can read a repository link, and what connecting it would index, without storing anything. POST /v1/workspaces/{workspace_id}/repositories/check
        body: link, folder?, name?, branch?, include?, exclude?, token?, token_username?, deploy_key?, host_key?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/repositories/check", {}, body, headers)[0]

    def cited_source(self, card_id, revision, *, index=None, headers=None):
        """The text a revision's citation pointed at (V0.6.10): the file as cited when it is unchanged or an earlier version with the recorded content is kept, otherwise the exact reason it cannot be shown. GET /v1/memory-cards/{card_id}/revisions/{revision}/source"""
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}/revisions/{_part(revision)}/source", {"index": index}, None, headers)[0]

    def clean_up_workspace(self, workspace_id, body, *, headers=None):
        """Removes everything stored in a workspace and keeps the workspace, its members and its settings. POST /v1/workspaces/{workspace_id}/cleanup
        body: confirm_name
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/cleanup", {}, body, headers)[0]

    def clear_repository_token(self, source_id, *, headers=None):
        """Clear repository token. DELETE /v1/repositories/{source_id}/token"""
        return self._call("DELETE", f"/v1/repositories/{_part(source_id)}/token", {}, None, headers)[0]

    def clear_search_history(self, workspace_id, *, headers=None):
        """Clear search history. DELETE /v1/workspaces/{workspace_id}/search/history"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/search/history", {}, None, headers)[0]

    def compare_artifact_versions(self, artifact_id, *, from_=None, to=None, headers=None):
        """Two versions of a file compared line by line. GET /v1/artifacts/{artifact_id}/compare"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/compare", {"from": from_, "to": to}, None, headers)[0]

    def compare_revisions(self, card_id, *, from_=None, to=None, headers=None):
        """Compare revisions. GET /v1/memory-cards/{card_id}/revisions/compare"""
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}/revisions/compare", {"from": from_, "to": to}, None, headers)[0]

    def complete_milestone(self, milestone_id, *, headers=None):
        """Complete milestone. POST /v1/milestones/{milestone_id}/complete"""
        return self._call("POST", f"/v1/milestones/{_part(milestone_id)}/complete", {}, None, headers)[0]

    def connect_connector(self, workspace_id, body, *, headers=None):
        """Connect connector. POST /v1/workspaces/{workspace_id}/connectors
        body: link, provider?, name?, token?, approve_sharing?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/connectors", {}, body, headers)[0]

    def connect_repository(self, workspace_id, body, *, headers=None):
        """Connect repository. POST /v1/workspaces/{workspace_id}/repositories
        body: link, folder?, name?, branch?, include?, exclude?, token?, token_username?, deploy_key?, host_key?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/repositories", {}, body, headers)[0]

    def copy_now(self, *, headers=None):
        """Copies the backups that have no checked second copy yet, now. POST /v1/system/backups/copy"""
        return self._call("POST", f"/v1/system/backups/copy", {}, None, headers)[0]

    def create_artifact_comment(self, artifact_id, body, *, idempotency_key=None, headers=None):
        """Create artifact comment. POST /v1/artifacts/{artifact_id}/comments
        body: body
        """
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/comments", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_collaboration_task(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create collaboration task. POST /v1/workspaces/{workspace_id}/tasks
        body: title, description?, status?, state_id?, priority?, assignee_user_id?, artifact_id?, project_id?, milestone_id?, parent_task_id?, expected_version?, references?, due_at?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/tasks", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_connector_webhook(self, source_id, *, headers=None):
        """Makes or replaces a connector's webhook secret (workspace administrators). POST /v1/connectors/{source_id}/webhook"""
        return self._call("POST", f"/v1/connectors/{_part(source_id)}/webhook", {}, None, headers)[0]

    def create_destination(self, workspace_id, body, *, headers=None):
        """Create destination. POST /v1/workspaces/{workspace_id}/chat-destinations
        body: name, url, digests
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/chat-destinations", {}, body, headers)[0]

    def create_endpoint(self, workspace_id, body, *, headers=None):
        """Create endpoint. POST /v1/workspaces/{workspace_id}/outbound-endpoints
        body: name, url, events
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/outbound-endpoints", {}, body, headers)[0]

    def create_folder(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create folder. POST /v1/workspaces/{workspace_id}/folders
        body: name, parent_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/folders", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_follow_up(self, artifact_id, body=None, *, idempotency_key=None, headers=None):
        """Makes a local task that follows a mirrored item up. POST /v1/artifacts/{artifact_id}/follow-up
        body: title?, description?, priority?, assignee_user_id?, project_id?, due_at?, allow_another?
        """
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/follow-up", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_glossary_term(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """A person who can edit adds a term; it is approved at once. POST /v1/workspaces/{workspace_id}/glossary
        body: term, synonyms?, definition?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/glossary", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_memory_card(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create memory card. POST /v1/workspaces/{workspace_id}/memory-cards
        body: title, body_markdown, source, confidence?, citations?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/memory-cards", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_milestone(self, project_id, body, *, idempotency_key=None, headers=None):
        """Create milestone. POST /v1/projects/{project_id}/milestones
        body: name, description?, due_date?, completion_rule?
        """
        return self._call("POST", f"/v1/projects/{_part(project_id)}/milestones", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_organization(self, body, *, idempotency_key=None, headers=None):
        """Create organization. POST /v1/organizations
        body: expected_version?, name, command, description?, instructions, tools?, inputs?, output_template?
        """
        return self._call("POST", f"/v1/organizations", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_organization_invitation(self, organization_id, body, *, headers=None):
        """Create organization invitation. POST /v1/organizations/{organization_id}/invitations
        body: email, role
        """
        return self._call("POST", f"/v1/organizations/{_part(organization_id)}/invitations", {}, body, headers)[0]

    def create_project(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create project. POST /v1/workspaces/{workspace_id}/projects
        body: name, goal?, status?, owner_user_id?, target_date?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/projects", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_recurring_task(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create recurring task. POST /v1/workspaces/{workspace_id}/recurring-tasks
        body: title, description?, priority?, assignee_user_id?, project_id?, due_after_days?, schedule, missed_policy?, paused?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/recurring-tasks", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_repository_webhook(self, source_id, *, headers=None):
        """Makes or replaces a repository's webhook secret (workspace administrators). POST /v1/repositories/{source_id}/webhook"""
        return self._call("POST", f"/v1/repositories/{_part(source_id)}/webhook", {}, None, headers)[0]

    def create_saved_search(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create saved search. POST /v1/workspaces/{workspace_id}/saved-searches
        body: name, query, artifact_types?, languages?, source_ids?, result_limit?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/saved-searches", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_service_account(self, body, *, headers=None):
        """Makes an account for a program, with its first token: no password, no browser session. POST /v1/system/service-accounts
        body: name, scope, expires_in_days
        """
        return self._call("POST", f"/v1/system/service-accounts", {}, body, headers)[0]

    def create_service_token(self, user_id, body, *, headers=None):
        """Makes another token for a program's account, to replace one that ends. POST /v1/system/service-accounts/{user_id}/tokens
        body: scope, expires_in_days
        """
        return self._call("POST", f"/v1/system/service-accounts/{_part(user_id)}/tokens", {}, body, headers)[0]

    def create_task_checklist_item(self, task_id, body, *, idempotency_key=None, headers=None):
        """Create task checklist item. POST /v1/tasks/{task_id}/checklist
        body: body
        """
        return self._call("POST", f"/v1/tasks/{_part(task_id)}/checklist", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_task_label(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create task label. POST /v1/workspaces/{workspace_id}/task-labels
        body: name, color?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/task-labels", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_task_view(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Saves a view. POST /v1/workspaces/{workspace_id}/task-views
        body: name, query?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/task-views", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_text_artifact(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create text artifact. POST /v1/workspaces/{workspace_id}/artifacts/text
        body: title, content, language?, folder_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/artifacts/text", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_token(self, body, *, headers=None):
        """Create token. POST /v1/profile/tokens
        body: name, scope, expires_in_days, workspace_ids?, current_password?, mfa_code?
        """
        return self._call("POST", f"/v1/profile/tokens", {}, body, headers)[0]

    def create_workflow_state(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Create workflow state. POST /v1/workspaces/{workspace_id}/workflow/states
        body: name, category
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/workflow/states", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_workspace(self, body, *, idempotency_key=None, headers=None):
        """Create workspace. POST /v1/workspaces
        body: expected_version?, name, command, description?, instructions, tools?, inputs?, output_template?
        """
        return self._call("POST", f"/v1/workspaces", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def create_workspace_invitation(self, workspace_id, body, *, headers=None):
        """Create workspace invitation. POST /v1/workspaces/{workspace_id}/invitations
        body: email, role
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/invitations", {}, body, headers)[0]

    def deactivate_user(self, user_id, *, headers=None):
        """Deactivates an account: it cannot sign in or use a token, its sessions, tokens and the invitations it sent end, and what it wrote stays. POST /v1/system/users/{user_id}/deactivate"""
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/deactivate", {}, None, headers)[0]

    def delete_artifact(self, artifact_id, *, headers=None):
        """Delete artifact. DELETE /v1/artifacts/{artifact_id}"""
        return self._call("DELETE", f"/v1/artifacts/{_part(artifact_id)}", {}, None, headers)[0]

    def delete_artifact_comment(self, comment_id, *, headers=None):
        """Delete artifact comment. DELETE /v1/comments/{comment_id}"""
        return self._call("DELETE", f"/v1/comments/{_part(comment_id)}", {}, None, headers)[0]

    def delete_collaboration_task(self, task_id, *, headers=None):
        """Delete collaboration task. DELETE /v1/tasks/{task_id}"""
        return self._call("DELETE", f"/v1/tasks/{_part(task_id)}", {}, None, headers)[0]

    def delete_connector(self, source_id, *, headers=None):
        """Delete connector. DELETE /v1/connectors/{source_id}"""
        return self._call("DELETE", f"/v1/connectors/{_part(source_id)}", {}, None, headers)[0]

    def delete_connector_webhook(self, source_id, *, headers=None):
        """Delete connector webhook. DELETE /v1/connectors/{source_id}/webhook"""
        return self._call("DELETE", f"/v1/connectors/{_part(source_id)}/webhook", {}, None, headers)[0]

    def delete_destination(self, id, *, headers=None):
        """Delete destination. DELETE /v1/chat-destinations/{id}"""
        return self._call("DELETE", f"/v1/chat-destinations/{_part(id)}", {}, None, headers)[0]

    def delete_endpoint(self, endpoint_id, *, headers=None):
        """Delete endpoint. DELETE /v1/outbound-endpoints/{endpoint_id}"""
        return self._call("DELETE", f"/v1/outbound-endpoints/{_part(endpoint_id)}", {}, None, headers)[0]

    def delete_memory_card(self, card_id, *, headers=None):
        """Delete memory card. DELETE /v1/memory-cards/{card_id}"""
        return self._call("DELETE", f"/v1/memory-cards/{_part(card_id)}", {}, None, headers)[0]

    def delete_milestone(self, milestone_id, *, headers=None):
        """Delete milestone. DELETE /v1/milestones/{milestone_id}"""
        return self._call("DELETE", f"/v1/milestones/{_part(milestone_id)}", {}, None, headers)[0]

    def delete_repository(self, source_id, *, headers=None):
        """Delete repository. DELETE /v1/repositories/{source_id}"""
        return self._call("DELETE", f"/v1/repositories/{_part(source_id)}", {}, None, headers)[0]

    def delete_repository_webhook(self, source_id, *, headers=None):
        """Delete repository webhook. DELETE /v1/repositories/{source_id}/webhook"""
        return self._call("DELETE", f"/v1/repositories/{_part(source_id)}/webhook", {}, None, headers)[0]

    def delete_saved_search(self, search_id, *, headers=None):
        """Delete saved search. DELETE /v1/saved-searches/{search_id}"""
        return self._call("DELETE", f"/v1/saved-searches/{_part(search_id)}", {}, None, headers)[0]

    def delete_search_check(self, workspace_id, check_id, *, headers=None):
        """Delete search check. DELETE /v1/workspaces/{workspace_id}/search-checks/{check_id}"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/search-checks/{_part(check_id)}", {}, None, headers)[0]

    def delete_search_pin(self, workspace_id, pin_id, *, headers=None):
        """Delete search pin. DELETE /v1/workspaces/{workspace_id}/search-pins/{pin_id}"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/search-pins/{_part(pin_id)}", {}, None, headers)[0]

    def delete_task_checklist_item(self, item_id, *, headers=None):
        """Delete task checklist item. DELETE /v1/task-checklist/{item_id}"""
        return self._call("DELETE", f"/v1/task-checklist/{_part(item_id)}", {}, None, headers)[0]

    def delete_task_comment(self, comment_id, *, headers=None):
        """Delete task comment. DELETE /v1/task-comments/{comment_id}"""
        return self._call("DELETE", f"/v1/task-comments/{_part(comment_id)}", {}, None, headers)[0]

    def delete_task_label(self, label_id, *, headers=None):
        """Delete task label. DELETE /v1/task-labels/{label_id}"""
        return self._call("DELETE", f"/v1/task-labels/{_part(label_id)}", {}, None, headers)[0]

    def delete_task_view(self, view_id, *, headers=None):
        """Delete task view. DELETE /v1/task-views/{view_id}"""
        return self._call("DELETE", f"/v1/task-views/{_part(view_id)}", {}, None, headers)[0]

    def delete_workflow_state(self, state_id, *, move_to=None, headers=None):
        """Delete workflow state. DELETE /v1/workflow-states/{state_id}"""
        return self._call("DELETE", f"/v1/workflow-states/{_part(state_id)}", {"move_to": move_to}, None, headers)[0]

    def delete_workspace(self, workspace_id, *, headers=None):
        """Delete workspace. DELETE /v1/workspaces/{workspace_id}"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}", {}, None, headers)[0]

    def download_artifact_file(self, artifact_id, *, headers=None):
        """Download artifact file. GET /v1/artifacts/{artifact_id}/file
        Returns bytes.
        """
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/file", {}, None, headers)[0]

    def download_log_file(self, day, *, headers=None):
        """A day's log file as a download. GET /v1/system/logs/files/{day}
        Returns bytes.
        """
        return self._call("GET", f"/v1/system/logs/files/{_part(day)}", {}, None, headers)[0]

    def effective_access(self, workspace_id, *, headers=None):
        """Who can open the workspace and why: each membership with its origin, and the system administrators who can open it without one. GET /v1/workspaces/{workspace_id}/effective-access"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/effective-access", {}, None, headers)[0]

    def end_user_sessions(self, user_id, *, headers=None):
        """Signs a user out of every device. POST /v1/system/users/{user_id}/sessions/end"""
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/sessions/end", {}, None, headers)[0]

    def export_audit(self, *, format=None, from_=None, to=None, scope=None, headers=None):
        """`GET /v1/system/audit/export?format=&from=&to=`: the audit trail of a date range as a download. GET /v1/system/audit/export
        Returns bytes.
        """
        return self._call("GET", f"/v1/system/audit/export", {"format": format, "from": from_, "to": to, "scope": scope}, None, headers)[0]

    def export_memory_card(self, card_id, *, headers=None):
        """Export memory card. GET /v1/memory-cards/{card_id}/export
        Returns bytes.
        """
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}/export", {}, None, headers)[0]

    def export_my_data(self, *, headers=None):
        """Browser session only (a token cannot take the whole account out); the person's own records, by their user id. GET /v1/me/export
        Returns bytes.
        """
        return self._call("GET", f"/v1/me/export", {}, None, headers)[0]

    def export_tasks_csv(self, workspace_id, *, view=None, project_id=None, milestone_id=None, assignee=None, priority=None, status=None, label=None, state=None, due_before=None, due_after=None, overdue=None, q=None, sort=None, limit=None, offset=None, column_limit=None, headers=None):
        """Export tasks csv. GET /v1/workspaces/{workspace_id}/tasks/export.csv
        Returns bytes.
        """
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/tasks/export.csv", {"view": view, "project_id": project_id, "milestone_id": milestone_id, "assignee": assignee, "priority": priority, "status": status, "label": label, "state": state, "due_before": due_before, "due_after": due_after, "overdue": overdue, "q": q, "sort": sort, "limit": limit, "offset": offset, "column_limit": column_limit}, None, headers)[0]

    def export_workspace(self, workspace_id, *, headers=None):
        """`GET /v1/workspaces/{id}/export`: the workspace as an archive, for its owners and administrators. GET /v1/workspaces/{workspace_id}/export
        Returns bytes.
        """
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/export", {}, None, headers)[0]

    def export_workspace_template(self, workspace_id, *, id=None, name=None, headers=None):
        """The workspace's setup as a template file to download (V0.2.191), for an owner or administrator. GET /v1/workspaces/{workspace_id}/template/file
        Returns bytes.
        """
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/template/file", {"id": id, "name": name}, None, headers)[0]

    def finish_upload(self, workspace_id, upload_id, body, *, idempotency_key=None, headers=None):
        """Finish upload. POST /v1/workspaces/{workspace_id}/uploads/{upload_id}/finish
        body: sha256?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/uploads/{_part(upload_id)}/finish", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def get_access_policy(self, workspace_id, *, headers=None):
        """Who joins this workspace without being asked, for anyone who can open it. GET /v1/workspaces/{workspace_id}/access-policy"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/access-policy", {}, None, headers)[0]

    def get_artifact(self, artifact_id, *, headers=None):
        """Get artifact. GET /v1/artifacts/{artifact_id}"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}", {}, None, headers)[0]

    def get_artifact_at_commit(self, artifact_id, commit, *, headers=None):
        """A repository file as it was at a commit (the one a citation names). GET /v1/artifacts/{artifact_id}/at/{commit}"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/at/{_part(commit)}", {}, None, headers)[0]

    def get_artifact_code_owners(self, artifact_id, *, headers=None):
        """The owners `CODEOWNERS` names for a file, each with the workspace member it stands for (V0.3.15). GET /v1/artifacts/{artifact_id}/code-owners"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/code-owners", {}, None, headers)[0]

    def get_artifact_decision(self, artifact_id, *, headers=None):
        """What a decision file says about itself, or nothing when the file holds no record (V0.11.297). GET /v1/artifacts/{artifact_id}/decision"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/decision", {}, None, headers)[0]

    def get_artifact_kind(self, artifact_id, *, headers=None):
        """What kind of document a file is, and why. GET /v1/artifacts/{artifact_id}/kind"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/kind", {}, None, headers)[0]

    def get_artifact_labels(self, artifact_id, *, headers=None):
        """The labels on a file. GET /v1/artifacts/{artifact_id}/labels"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/labels", {}, None, headers)[0]

    def get_artifact_lifecycle(self, artifact_id, *, headers=None):
        """Get artifact lifecycle. GET /v1/artifacts/{artifact_id}/lifecycle"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/lifecycle", {}, None, headers)[0]

    def get_artifact_mentions(self, artifact_id, *, headers=None):
        """The items that name an artifact (issues, pull requests), and what the artifact itself names. GET /v1/artifacts/{artifact_id}/mentions"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/mentions", {}, None, headers)[0]

    def get_artifact_version_text(self, artifact_id, version, *, headers=None):
        """The text of one version, current or earlier. GET /v1/artifacts/{artifact_id}/versions/{version}"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/versions/{_part(version)}", {}, None, headers)[0]

    def get_assignment(self, workspace_id, *, kind=None, id=None, headers=None):
        """Get assignment. GET /v1/workspaces/{workspace_id}/review-assignment"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/review-assignment", {"kind": kind, "id": id}, None, headers)[0]

    def get_collaboration_task(self, task_id, *, headers=None):
        """Get collaboration task. GET /v1/tasks/{task_id}"""
        return self._call("GET", f"/v1/tasks/{_part(task_id)}", {}, None, headers)[0]

    def get_connector(self, source_id, *, headers=None):
        """Get connector. GET /v1/connectors/{source_id}"""
        return self._call("GET", f"/v1/connectors/{_part(source_id)}", {}, None, headers)[0]

    def get_digest_settings(self, workspace_id, *, headers=None):
        """Get digest settings. GET /v1/workspaces/{workspace_id}/digests"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/digests", {}, None, headers)[0]

    def get_embedding_progress(self, workspace_id, *, headers=None):
        """Get embedding progress. GET /v1/workspaces/{workspace_id}/embedding"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/embedding", {}, None, headers)[0]

    def get_file_digest(self, artifact_id, *, headers=None):
        """Get file digest. GET /v1/artifacts/{artifact_id}/digest"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/digest", {}, None, headers)[0]

    def get_folder_digest(self, workspace_id, folder_id, *, headers=None):
        """Get folder digest. GET /v1/workspaces/{workspace_id}/folders/{folder_id}/digest"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/folders/{_part(folder_id)}/digest", {}, None, headers)[0]

    def get_index_exclusions(self, workspace_id, *, headers=None):
        """Get index exclusions. GET /v1/workspaces/{workspace_id}/index-exclusions"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/index-exclusions", {}, None, headers)[0]

    def get_job(self, job_id, *, headers=None):
        """Get job. GET /v1/jobs/{job_id}"""
        return self._call("GET", f"/v1/jobs/{_part(job_id)}", {}, None, headers)[0]

    def get_mail(self, *, limit=None, headers=None):
        """The mail page: settings (never the password), what the outbox holds and the latest messages. GET /v1/system/mail"""
        return self._call("GET", f"/v1/system/mail", {"limit": limit}, None, headers)[0]

    def get_maintenance(self, *, headers=None):
        """Get maintenance. GET /v1/system/maintenance"""
        return self._call("GET", f"/v1/system/maintenance", {}, None, headers)[0]

    def get_memory_card(self, card_id, *, headers=None):
        """Get memory card. GET /v1/memory-cards/{card_id}"""
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}", {}, None, headers)[0]

    def get_milestone(self, milestone_id, *, headers=None):
        """Get milestone. GET /v1/milestones/{milestone_id}"""
        return self._call("GET", f"/v1/milestones/{_part(milestone_id)}", {}, None, headers)[0]

    def get_notification_preferences(self, *, headers=None):
        """What a person chose for each kind of notice (the default is both). GET /v1/profile/notification-preferences"""
        return self._call("GET", f"/v1/profile/notification-preferences", {}, None, headers)[0]

    def get_onboarding(self, workspace_id, *, headers=None):
        """Get onboarding. GET /v1/workspaces/{workspace_id}/onboarding"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/onboarding", {}, None, headers)[0]

    def get_policy(self, workspace_id, *, headers=None):
        """Get policy. GET /v1/workspaces/{workspace_id}/approval-policy"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/approval-policy", {}, None, headers)[0]

    def get_profile(self, *, headers=None):
        """Get profile. GET /v1/profile"""
        return self._call("GET", f"/v1/profile", {}, None, headers)[0]

    def get_project(self, project_id, *, headers=None):
        """Get project. GET /v1/projects/{project_id}"""
        return self._call("GET", f"/v1/projects/{_part(project_id)}", {}, None, headers)[0]

    def get_project_brief(self, project_id, *, headers=None):
        """The project with what its brief cites. GET /v1/projects/{project_id}/brief"""
        return self._call("GET", f"/v1/projects/{_part(project_id)}/brief", {}, None, headers)[0]

    def get_project_update(self, update_id, *, headers=None):
        """Get project update. GET /v1/project-updates/{update_id}"""
        return self._call("GET", f"/v1/project-updates/{_part(update_id)}", {}, None, headers)[0]

    def get_project_update_draft(self, project_id, *, headers=None):
        """What the product can offer someone about to write an update: the counts as they are, the milestones and the tasks that are blocked, and the update before. **It never suggests a health**: that is the author's judgement. GET /v1/projects/{project_id}/update-draft"""
        return self._call("GET", f"/v1/projects/{_part(project_id)}/update-draft", {}, None, headers)[0]

    def get_recurring_task(self, recurring_id, *, headers=None):
        """Get recurring task. GET /v1/recurring-tasks/{recurring_id}"""
        return self._call("GET", f"/v1/recurring-tasks/{_part(recurring_id)}", {}, None, headers)[0]

    def get_repository(self, source_id, *, headers=None):
        """Get repository. GET /v1/repositories/{source_id}"""
        return self._call("GET", f"/v1/repositories/{_part(source_id)}", {}, None, headers)[0]

    def get_repository_detail(self, source_id, *, headers=None):
        """The repository page: its sync state, the overview of what it holds, and the last AI summary. GET /v1/repositories/{source_id}/detail"""
        return self._call("GET", f"/v1/repositories/{_part(source_id)}/detail", {}, None, headers)[0]

    def get_retrieval_facets(self, workspace_id, *, headers=None):
        """Get retrieval facets. GET /v1/workspaces/{workspace_id}/retrieval-facets"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/retrieval-facets", {}, None, headers)[0]

    def get_search_language(self, workspace_id, *, headers=None):
        """Get search language. GET /v1/workspaces/{workspace_id}/search-language"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search-language", {}, None, headers)[0]

    def get_task_board(self, workspace_id, *, view=None, project_id=None, milestone_id=None, assignee=None, priority=None, status=None, label=None, state=None, due_before=None, due_after=None, overdue=None, q=None, sort=None, limit=None, offset=None, column_limit=None, headers=None):
        """The board: the same filtered work as the list, one column for each workflow state, each with its count and its first tasks. GET /v1/workspaces/{workspace_id}/task-board"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/task-board", {"view": view, "project_id": project_id, "milestone_id": milestone_id, "assignee": assignee, "priority": priority, "status": status, "label": label, "state": state, "due_before": due_before, "due_after": due_after, "overdue": overdue, "q": q, "sort": sort, "limit": limit, "offset": offset, "column_limit": column_limit}, None, headers)[0]

    def get_task_detail(self, workspace_id, task_ref, *, headers=None):
        """A task by its identifier: `T-12`, `12` or its id. GET /v1/workspaces/{workspace_id}/tasks/{task_ref}"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/tasks/{_part(task_ref)}", {}, None, headers)[0]

    def get_task_watch(self, task_id, *, headers=None):
        """Get task watch. GET /v1/tasks/{task_id}/watch"""
        return self._call("GET", f"/v1/tasks/{_part(task_id)}/watch", {}, None, headers)[0]

    def get_text_recognition(self, workspace_id, *, headers=None):
        """Get text recognition. GET /v1/workspaces/{workspace_id}/text-recognition"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/text-recognition", {}, None, headers)[0]

    def get_workflow(self, workspace_id, *, headers=None):
        """Get workflow. GET /v1/workspaces/{workspace_id}/workflow"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/workflow", {}, None, headers)[0]

    def health(self, *, headers=None):
        """Health. GET /health"""
        return self._call("GET", f"/health", {}, None, headers)[0]

    def import_job(self, job_id, *, headers=None):
        """`GET /v1/workspaces/import/jobs/{id}`: where a background import is. GET /v1/workspaces/import/jobs/{job_id}"""
        return self._call("GET", f"/v1/workspaces/import/jobs/{_part(job_id)}", {}, None, headers)[0]

    def import_tasks_csv(self, workspace_id, body, *, headers=None):
        """Import tasks csv. POST /v1/workspaces/{workspace_id}/tasks/import
        body: csv, mapping?, dry_run?, skip_invalid?, import_key?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/tasks/import", {}, body, headers)[0]

    def import_workspace(self, body, *, organization_id=None, workspace_id=None, dry_run=None, name=None, background=None, headers=None):
        """`POST /v1/workspaces/import?organization_id=&dry_run=&name=`: the body is the archive. 200 with a report for a dry run, 201 with the new workspace. POST /v1/workspaces/import
        body: bytes
        Returns bytes.
        """
        return self._call("POST", f"/v1/workspaces/import", {"organization_id": organization_id, "workspace_id": workspace_id, "dry_run": dry_run, "name": name, "background": background}, body, headers)[0]

    def index_artifact(self, artifact_id, *, headers=None):
        """Re-indexes one artifact. POST /v1/artifacts/{artifact_id}/index"""
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/index", {}, None, headers)[0]

    def index_workspace(self, workspace_id, *, headers=None):
        """Re-indexes the whole workspace. POST /v1/workspaces/{workspace_id}/index"""
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/index", {}, None, headers)[0]

    def issue_password_reset(self, user_id, *, headers=None):
        """System › Users: a one-time link that lets the user choose a new password. POST /v1/system/users/{user_id}/password-reset"""
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/password-reset", {}, None, headers)[0]

    def list_archive(self, artifact_id, *, headers=None):
        """List archive. GET /v1/artifacts/{artifact_id}/archive"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/archive", {}, None, headers)[0]

    def list_artifact_chunks(self, artifact_id, *, limit=None, cursor=None, headers=None):
        """List artifact chunks. GET /v1/artifacts/{artifact_id}/chunks
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/artifacts/{_part(artifact_id)}/chunks", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/chunks", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_artifact_comments(self, artifact_id, *, limit=None, cursor=None, headers=None):
        """List artifact comments. GET /v1/artifacts/{artifact_id}/comments
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/artifacts/{_part(artifact_id)}/comments", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/comments", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_artifact_index_failures(self, workspace_id, *, headers=None):
        """List artifact index failures. GET /v1/workspaces/{workspace_id}/artifacts/index-failures"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/artifacts/index-failures", {}, None, headers)[0]

    def list_artifact_lifecycle_events(self, artifact_id, *, headers=None):
        """List artifact lifecycle events. GET /v1/artifacts/{artifact_id}/lifecycle/history"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/lifecycle/history", {}, None, headers)[0]

    def list_artifact_versions(self, artifact_id, *, headers=None):
        """Every version of an uploaded file, the current one first. GET /v1/artifacts/{artifact_id}/versions"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/versions", {}, None, headers)[0]

    def list_artifacts(self, workspace_id, *, limit=None, offset=None, cursor=None, headers=None):
        """List artifacts. GET /v1/workspaces/{workspace_id}/artifacts
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/artifacts", {"limit": limit, "offset": offset, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/artifacts", {"limit": limit, "offset": offset, "cursor": cursor}, None, headers)[0]

    def list_child_tasks(self, task_id, *, headers=None):
        """The direct sub-tasks of a task, open ones first. GET /v1/tasks/{task_id}/children"""
        return self._call("GET", f"/v1/tasks/{_part(task_id)}/children", {}, None, headers)[0]

    def list_collaboration_tasks(self, workspace_id, *, label=None, limit=None, cursor=None, headers=None):
        """List collaboration tasks. GET /v1/workspaces/{workspace_id}/tasks
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/tasks", {"label": label, "limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/tasks", {"label": label, "limit": limit, "cursor": cursor}, None, headers)[0]

    def list_connector_webhook_deliveries(self, source_id, *, headers=None):
        """The calls a connector's webhook received (writers). GET /v1/connectors/{source_id}/webhook/deliveries"""
        return self._call("GET", f"/v1/connectors/{_part(source_id)}/webhook/deliveries", {}, None, headers)[0]

    def list_connectors(self, workspace_id, *, headers=None):
        """List connectors. GET /v1/workspaces/{workspace_id}/connectors"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/connectors", {}, None, headers)[0]

    def list_deliveries(self, endpoint_id, *, limit=None, headers=None):
        """List deliveries. GET /v1/outbound-endpoints/{endpoint_id}/deliveries"""
        return self._call("GET", f"/v1/outbound-endpoints/{_part(endpoint_id)}/deliveries", {"limit": limit}, None, headers)[0]

    def list_destinations(self, workspace_id, *, headers=None):
        """List destinations. GET /v1/workspaces/{workspace_id}/chat-destinations"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/chat-destinations", {}, None, headers)[0]

    def list_endpoints(self, workspace_id, *, headers=None):
        """List endpoints. GET /v1/workspaces/{workspace_id}/outbound-endpoints"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/outbound-endpoints", {}, None, headers)[0]

    def list_folders(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """List folders. GET /v1/workspaces/{workspace_id}/folders
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/folders", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/folders", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_follow_ups(self, artifact_id, *, headers=None):
        """The tracker's state of a mirrored item, and every local task and project that cites it. GET /v1/artifacts/{artifact_id}/follow-ups"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/follow-ups", {}, None, headers)[0]

    def list_glossary(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """The glossary of a workspace, proposed terms included (V0.11.301). GET /v1/workspaces/{workspace_id}/glossary
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/glossary", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/glossary", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_guests(self, workspace_id, *, headers=None):
        """The guests of the workspace and when their access ends, for its administrators. GET /v1/workspaces/{workspace_id}/guests"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/guests", {}, None, headers)[0]

    def list_memory_cards(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """List memory cards. GET /v1/workspaces/{workspace_id}/memory-cards
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/memory-cards", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/memory-cards", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_milestones(self, project_id, *, headers=None):
        """List milestones. GET /v1/projects/{project_id}/milestones"""
        return self._call("GET", f"/v1/projects/{_part(project_id)}/milestones", {}, None, headers)[0]

    def list_names_in_files(self, workspace_id, *, headers=None):
        """List names in files. GET /v1/workspaces/{workspace_id}/names"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/names", {}, None, headers)[0]

    def list_notifications(self, *, headers=None):
        """List notifications. GET /v1/notifications"""
        return self._call("GET", f"/v1/notifications", {}, None, headers)[0]

    def list_organization_invitations(self, organization_id, *, headers=None):
        """List organization invitations. GET /v1/organizations/{organization_id}/invitations"""
        return self._call("GET", f"/v1/organizations/{_part(organization_id)}/invitations", {}, None, headers)[0]

    def list_organization_members(self, organization_id, *, limit=None, cursor=None, headers=None):
        """List organization members. GET /v1/organizations/{organization_id}/members
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/organizations/{_part(organization_id)}/members", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/organizations/{_part(organization_id)}/members", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_organization_templates(self, organization_id, *, headers=None):
        """The organization's templates, newest version of each. GET /v1/organizations/{organization_id}/templates"""
        return self._call("GET", f"/v1/organizations/{_part(organization_id)}/templates", {}, None, headers)[0]

    def list_organizations(self, *, headers=None):
        """The caller's organizations; every organization for a system administrator. GET /v1/organizations"""
        return self._call("GET", f"/v1/organizations", {}, None, headers)[0]

    def list_outbox(self, *, limit=None, headers=None):
        """The latest messages of the outbox, newest first (administrators). GET /v1/system/mail/outbox"""
        return self._call("GET", f"/v1/system/mail/outbox", {"limit": limit}, None, headers)[0]

    def list_own_ai_keys(self, *, headers=None):
        """`GET /v1/profile/ai-keys`: the cloud providers a key can be given for, and whether the caller gave one. GET /v1/profile/ai-keys"""
        return self._call("GET", f"/v1/profile/ai-keys", {}, None, headers)[0]

    def list_profile_tasks(self, *, headers=None):
        """List profile tasks. GET /v1/profile/tasks"""
        return self._call("GET", f"/v1/profile/tasks", {}, None, headers)[0]

    def list_project_updates(self, project_id, *, include=None, headers=None):
        """List project updates. GET /v1/projects/{project_id}/updates"""
        return self._call("GET", f"/v1/projects/{_part(project_id)}/updates", {"include": include}, None, headers)[0]

    def list_projects(self, workspace_id, *, status=None, limit=None, cursor=None, headers=None):
        """List projects. GET /v1/workspaces/{workspace_id}/projects
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/projects", {"status": status, "limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/projects", {"status": status, "limit": limit, "cursor": cursor}, None, headers)[0]

    def list_projects_citing(self, workspace_id, *, kind=None, target_id=None, headers=None):
        """The backlinks of a card or a file: the projects whose brief cites it. GET /v1/workspaces/{workspace_id}/projects/citing"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/projects/citing", {"kind": kind, "target_id": target_id}, None, headers)[0]

    def list_recurring_tasks(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """List recurring tasks. GET /v1/workspaces/{workspace_id}/recurring-tasks
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/recurring-tasks", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/recurring-tasks", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_related_items(self, artifact_id, *, headers=None):
        """List related items. GET /v1/artifacts/{artifact_id}/related"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/related", {}, None, headers)[0]

    def list_repositories(self, workspace_id, *, headers=None):
        """List repositories. GET /v1/workspaces/{workspace_id}/repositories"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/repositories", {}, None, headers)[0]

    def list_repository_files(self, source_id, *, limit=None, cursor=None, headers=None):
        """List repository files. GET /v1/repositories/{source_id}/files
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/repositories/{_part(source_id)}/files", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/repositories/{_part(source_id)}/files", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_repository_webhook_deliveries(self, source_id, *, headers=None):
        """The calls a repository's webhook received (writers). GET /v1/repositories/{source_id}/webhook/deliveries"""
        return self._call("GET", f"/v1/repositories/{_part(source_id)}/webhook/deliveries", {}, None, headers)[0]

    def list_revisions(self, card_id, *, limit=None, before=None, headers=None):
        """List revisions. GET /v1/memory-cards/{card_id}/revisions"""
        return self._call("GET", f"/v1/memory-cards/{_part(card_id)}/revisions", {"limit": limit, "before": before}, None, headers)[0]

    def list_saved_searches(self, workspace_id, *, headers=None):
        """List saved searches. GET /v1/workspaces/{workspace_id}/saved-searches"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/saved-searches", {}, None, headers)[0]

    def list_search_alerts(self, workspace_id, *, headers=None):
        """The saved searches of a workspace the caller is told about. GET /v1/workspaces/{workspace_id}/search-alerts"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search-alerts", {}, None, headers)[0]

    def list_search_checks(self, workspace_id, *, headers=None):
        """List search checks. GET /v1/workspaces/{workspace_id}/search-checks"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search-checks", {}, None, headers)[0]

    def list_search_feedback(self, workspace_id, *, status=None, headers=None):
        """The requests the caller may see: all of a workspace's for an owner or administrator, their own for anyone else. GET /v1/workspaces/{workspace_id}/search-feedback"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search-feedback", {"status": status}, None, headers)[0]

    def list_search_pins(self, workspace_id, *, q=None, headers=None):
        """List search pins. GET /v1/workspaces/{workspace_id}/search-pins"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search-pins", {"q": q}, None, headers)[0]

    def list_task_checklist(self, task_id, *, headers=None):
        """List task checklist. GET /v1/tasks/{task_id}/checklist"""
        return self._call("GET", f"/v1/tasks/{_part(task_id)}/checklist", {}, None, headers)[0]

    def list_task_comments(self, task_id, *, limit=None, cursor=None, headers=None):
        """List task comments. GET /v1/tasks/{task_id}/comments
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/tasks/{_part(task_id)}/comments", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/tasks/{_part(task_id)}/comments", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_task_dependencies(self, task_id, *, headers=None):
        """List task dependencies. GET /v1/tasks/{task_id}/dependencies"""
        return self._call("GET", f"/v1/tasks/{_part(task_id)}/dependencies", {}, None, headers)[0]

    def list_task_labels(self, workspace_id, *, headers=None):
        """List task labels. GET /v1/workspaces/{workspace_id}/task-labels"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/task-labels", {}, None, headers)[0]

    def list_task_page(self, workspace_id, *, view=None, project_id=None, milestone_id=None, assignee=None, priority=None, status=None, label=None, state=None, due_before=None, due_after=None, overdue=None, q=None, sort=None, limit=None, offset=None, column_limit=None, headers=None):
        """List task page. GET /v1/workspaces/{workspace_id}/task-list"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/task-list", {"view": view, "project_id": project_id, "milestone_id": milestone_id, "assignee": assignee, "priority": priority, "status": status, "label": label, "state": state, "due_before": due_before, "due_after": due_after, "overdue": overdue, "q": q, "sort": sort, "limit": limit, "offset": offset, "column_limit": column_limit}, None, headers)[0]

    def list_task_references(self, task_id, *, headers=None):
        """List task references. GET /v1/tasks/{task_id}/references"""
        return self._call("GET", f"/v1/tasks/{_part(task_id)}/references", {}, None, headers)[0]

    def list_task_views(self, workspace_id, *, headers=None):
        """List task views. GET /v1/workspaces/{workspace_id}/task-views"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/task-views", {}, None, headers)[0]

    def list_tasks_citing(self, workspace_id, *, kind=None, target_id=None, headers=None):
        """The tasks of a workspace that cite a file or a memory card, newest first (V0.11.11): the other direction of a task's references, so a card or a file can show the work that cites it. GET /v1/workspaces/{workspace_id}/tasks/citing"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/tasks/citing", {"kind": kind, "target_id": target_id}, None, headers)[0]

    def list_templates(self, *, headers=None):
        """The templates this server offers, `general` first: the built-in and operator templates, and the ones saved by an organization the person belongs to. GET /v1/templates"""
        return self._call("GET", f"/v1/templates", {}, None, headers)[0]

    def list_tokens(self, *, headers=None):
        """List tokens. GET /v1/profile/tokens"""
        return self._call("GET", f"/v1/profile/tokens", {}, None, headers)[0]

    def list_trash(self, workspace_id, *, headers=None):
        """What can be put back. GET /v1/workspaces/{workspace_id}/trash"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/trash", {}, None, headers)[0]

    def list_users(self, *, limit=None, cursor=None, headers=None):
        """List users. GET /v1/system/users
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/system/users", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/system/users", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_workspace_activity(self, workspace_id, *, headers=None):
        """List workspace activity. GET /v1/workspaces/{workspace_id}/activity"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/activity", {}, None, headers)[0]

    def list_workspace_invitations(self, workspace_id, *, headers=None):
        """List workspace invitations. GET /v1/workspaces/{workspace_id}/invitations"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/invitations", {}, None, headers)[0]

    def list_workspace_jobs(self, workspace_id, *, kind=None, status=None, limit=None, cursor=None, headers=None):
        """List workspace jobs. GET /v1/workspaces/{workspace_id}/jobs
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/jobs", {"kind": kind, "status": status, "limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/jobs", {"kind": kind, "status": status, "limit": limit, "cursor": cursor}, None, headers)[0]

    def list_workspace_members(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """List workspace members. GET /v1/workspaces/{workspace_id}/members
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/members", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/members", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def list_workspaces(self, *, headers=None):
        """The caller's workspaces; every workspace for a system administrator. GET /v1/workspaces"""
        return self._call("GET", f"/v1/workspaces", {}, None, headers)[0]

    def log_files(self, *, headers=None):
        """The day files kept, and how logging is set up now. GET /v1/system/logs/files"""
        return self._call("GET", f"/v1/system/logs/files", {}, None, headers)[0]

    def login(self, body, *, headers=None):
        """Login. POST /v1/auth/login
        body: email, password, refresh_token?, mfa_code?, time_zone?
        """
        return self._call("POST", f"/v1/auth/login", {}, body, headers)[0]

    def logout(self, body, *, headers=None):
        """Logout. POST /v1/auth/logout
        body: refresh_token?
        """
        return self._call("POST", f"/v1/auth/logout", {}, body, headers)[0]

    def logout_everywhere(self, body=None, *, headers=None):
        """Logout everywhere. POST /v1/auth/logout-all
        body: revoke_tokens?
        """
        return self._call("POST", f"/v1/auth/logout-all", {}, body, headers)[0]

    def mark_all_notifications_read(self, *, headers=None):
        """Mark all notifications read. POST /v1/notifications/read-all"""
        return self._call("POST", f"/v1/notifications/read-all", {}, None, headers)[0]

    def mark_notification_read(self, notification_id, *, headers=None):
        """Mark notification read. POST /v1/notifications/{notification_id}/read"""
        return self._call("POST", f"/v1/notifications/{_part(notification_id)}/read", {}, None, headers)[0]

    def mcp(self, body, *, headers=None):
        """Mcp. POST /v1/mcp
        Returns bytes.
        """
        return self._call("POST", f"/v1/mcp", {}, body, headers)[0]

    def merge_task_labels(self, label_id, body, *, headers=None):
        """Moves every task of one label to another and removes the first. POST /v1/task-labels/{label_id}/merge
        body: into_label_id
        """
        return self._call("POST", f"/v1/task-labels/{_part(label_id)}/merge", {}, body, headers)[0]

    def move_artifact(self, artifact_id, body, *, headers=None):
        """Move artifact. PUT /v1/artifacts/{artifact_id}/folder
        body: folder_id?
        """
        return self._call("PUT", f"/v1/artifacts/{_part(artifact_id)}/folder", {}, body, headers)[0]

    def move_folder(self, workspace_id, folder_id, body, *, headers=None):
        """Moves a folder, with its contents, below another folder or to the top level. POST /v1/workspaces/{workspace_id}/folders/{folder_id}/move
        body: parent_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/folders/{_part(folder_id)}/move", {}, body, headers)[0]

    def move_task(self, task_id, body, *, headers=None):
        """Moves a task to another column: the same save as any status change, with the same version check, so a move that loses a race or is not allowed answers with the reason and (for a stale one) the task as it is now, and the client can put the card back. POST /v1/tasks/{task_id}/move
        body: state_id, expected_version?
        """
        return self._call("POST", f"/v1/tasks/{_part(task_id)}/move", {}, body, headers)[0]

    def my_work(self, *, headers=None):
        """My work. GET /v1/profile/work"""
        return self._call("GET", f"/v1/profile/work", {}, None, headers)[0]

    def offboard_user(self, user_id, body, *, headers=None):
        """Offboards an account in one guarded step: everything it owns and every open task and review goes to the person chosen, then the account is deactivated and the result is checked. POST /v1/system/users/{user_id}/offboard
        body: transfer_to?
        """
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/offboard", {}, body, headers)[0]

    def offboarding_preview(self, user_id, *, headers=None):
        """What offboarding an account involves, before anything is done: what it owns, its open tasks and reviews, and what deactivating ends. GET /v1/system/users/{user_id}/offboarding"""
        return self._call("GET", f"/v1/system/users/{_part(user_id)}/offboarding", {}, None, headers)[0]

    def open_search_pin(self, workspace_id, pin_id, *, headers=None):
        """Counts that a reader opened a pinned result. POST /v1/workspaces/{workspace_id}/search-pins/{pin_id}/open"""
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search-pins/{_part(pin_id)}/open", {}, None, headers)[0]

    def openapi(self, *, headers=None):
        """The description of this API (V0.12.157), as `scripts/build-openapi.mjs` wrote it when the server was built. GET /v1/openapi.json
        Returns bytes.
        """
        return self._call("GET", f"/v1/openapi.json", {}, None, headers)[0]

    def organization_overview(self, organization_id, *, headers=None):
        """The Overview tab of an organization: totals, one row for each workspace of it the caller can open, and its recent activity. GET /v1/organizations/{organization_id}/overview"""
        return self._call("GET", f"/v1/organizations/{_part(organization_id)}/overview", {}, None, headers)[0]

    def organization_template_versions(self, organization_id, template_id, *, headers=None):
        """Every saved version of one template, newest first, with its file. GET /v1/organizations/{organization_id}/templates/{template_id}/versions"""
        return self._call("GET", f"/v1/organizations/{_part(organization_id)}/templates/{_part(template_id)}/versions", {}, None, headers)[0]

    def pause_recurring_task(self, recurring_id, *, headers=None):
        """Pause recurring task. POST /v1/recurring-tasks/{recurring_id}/pause"""
        return self._call("POST", f"/v1/recurring-tasks/{_part(recurring_id)}/pause", {}, None, headers)[0]

    def preview_access_policy(self, workspace_id, body, *, headers=None):
        """What a policy change would do, before it is made. POST /v1/workspaces/{workspace_id}/access-policy/preview
        body: policy
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/access-policy/preview", {}, body, headers)[0]

    def preview_archive_entry(self, artifact_id, *, name=None, headers=None):
        """Preview archive entry. GET /v1/artifacts/{artifact_id}/archive-entry"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/archive-entry", {"name": name}, None, headers)[0]

    def preview_folder_move(self, workspace_id, folder_id, *, parent_id=None, headers=None):
        """What moving a folder would do, before it is done (V0.6.24): what is inside, what stays attached, where it would end up and, when the move would be refused, why. GET /v1/workspaces/{workspace_id}/folders/{folder_id}/move-preview"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/folders/{_part(folder_id)}/move-preview", {"parent_id": parent_id}, None, headers)[0]

    def preview_invitation(self, body, *, headers=None):
        """Public: what an invitation link is for, so the invitee knows what they join before creating an account or signing in. POST /v1/invitations/preview
        body: token
        """
        return self._call("POST", f"/v1/invitations/preview", {}, body, headers)[0]

    def public_preview(self, id, *, headers=None):
        """Shows the publisher exactly what readers get (V0.8.17): the snapshot while it is live, and nothing once it is withdrawn or stale. GET /v1/publications/{id}/public-preview"""
        return self._call("GET", f"/v1/publications/{_part(id)}/public-preview", {}, None, headers)[0]

    def publications_list(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """List. GET /v1/workspaces/{workspace_id}/publications
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/publications", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/publications", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def publications_preview(self, artifact_id, *, headers=None):
        """Preview. POST /v1/artifacts/{artifact_id}/publication-preview"""
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/publication-preview", {}, None, headers)[0]

    def publications_publish(self, artifact_id, body, *, headers=None):
        """Publish. POST /v1/artifacts/{artifact_id}/publication
        body: review_token, title?
        """
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/publication", {}, body, headers)[0]

    def publications_republish(self, id, body, *, headers=None):
        """Replaces the snapshot with the original as it is now, after the publisher reviewed the new preview, and makes it live again. POST /v1/publications/{id}/republish
        body: review_token, title?
        """
        return self._call("POST", f"/v1/publications/{_part(id)}/republish", {}, body, headers)[0]

    def publications_withdraw(self, id, *, headers=None):
        """Withdraw. POST /v1/publications/{id}/withdraw"""
        return self._call("POST", f"/v1/publications/{_part(id)}/withdraw", {}, None, headers)[0]

    def publish_project_update(self, project_id, body, *, idempotency_key=None, headers=None):
        """Publish project update. POST /v1/projects/{project_id}/updates
        body: health, summary, reason, milestone_ids?, task_ids?, evidence_ids?, memory_card_ids?
        """
        return self._call("POST", f"/v1/projects/{_part(project_id)}/updates", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def purge_trash_item(self, workspace_id, trash_id, *, headers=None):
        """Removes an item from trash for good. DELETE /v1/workspaces/{workspace_id}/trash/{trash_id}"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/trash/{_part(trash_id)}", {}, None, headers)[0]

    def put_branding(self, body, *, headers=None):
        """Put branding. PUT /v1/system/instance
        body: name?, description?, logo?
        """
        return self._call("PUT", f"/v1/system/instance", {}, body, headers)[0]

    def put_mail(self, body, *, headers=None):
        """Saves the mail server. PUT /v1/system/mail
        body: enabled, host, port, security, username?, password?, from_address, from_name?
        """
        return self._call("PUT", f"/v1/system/mail", {}, body, headers)[0]

    def query_artifacts(self, workspace_id, body, *, limit=None, offset=None, cursor=None, headers=None):
        """Query artifacts. POST /v1/workspaces/{workspace_id}/artifacts/query
        body: query?, artifact_types?, languages?, source_ids?, indexed?, folder_id?, top_level?, label_id?, ledger_only?, kinds?, sort?, descending?
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("POST", f"/v1/workspaces/{_part(workspace_id)}/artifacts/query", {"limit": limit, "offset": offset, "cursor": cursor}, body, headers)
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/artifacts/query", {"limit": limit, "offset": offset, "cursor": cursor}, body, headers)[0]

    def reactivate_user(self, user_id, *, headers=None):
        """Lets a deactivated account sign in again, with the password it had. POST /v1/system/users/{user_id}/reactivate"""
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/reactivate", {}, None, headers)[0]

    def read_passages(self, artifact_id, *, around=None, headers=None):
        """What the index read in a file, for whoever may read the file: the preview of a result and the search inside a file. GET /v1/artifacts/{artifact_id}/passages"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/passages", {"around": around}, None, headers)[0]

    def read_search(self, workspace_id, *, q=None, headers=None):
        """How a search is read: its words, its signs, and what the workspace adds. GET /v1/workspaces/{workspace_id}/search/reading"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search/reading", {"q": q}, None, headers)[0]

    def readiness(self, *, headers=None):
        """Readiness for load balancers and orchestrators: the database answers. GET /health/ready"""
        return self._call("GET", f"/health/ready", {}, None, headers)[0]

    def receive_connector_webhook(self, source_id, body, *, headers=None):
        """Public. POST /v1/webhooks/connectors/{source_id}
        body: bytes
        """
        return self._call("POST", f"/v1/webhooks/connectors/{_part(source_id)}", {}, body, headers)[0]

    def receive_repository_webhook(self, source_id, body, *, headers=None):
        """Public. POST /v1/webhooks/repositories/{source_id}
        body: bytes
        """
        return self._call("POST", f"/v1/webhooks/repositories/{_part(source_id)}", {}, body, headers)[0]

    def refresh_session(self, body, *, headers=None):
        """Exchanges a valid refresh token for a new access token and a rotated refresh token. POST /v1/auth/refresh
        body: refresh_token?
        """
        return self._call("POST", f"/v1/auth/refresh", {}, body, headers)[0]

    def release_connector(self, source_id, *, headers=None):
        """Lets a quarantined connector's evidence be served again, after the source answers for the partition with the stored token (V0.8.2). POST /v1/connectors/{source_id}/release"""
        return self._call("POST", f"/v1/connectors/{_part(source_id)}/release", {}, None, headers)[0]

    def remove_organization_member(self, organization_id, user_id, *, headers=None):
        """Remove organization member. DELETE /v1/organizations/{organization_id}/members/{user_id}"""
        return self._call("DELETE", f"/v1/organizations/{_part(organization_id)}/members/{_part(user_id)}", {}, None, headers)[0]

    def remove_own_ai_key(self, connection_id, *, headers=None):
        """`DELETE /v1/profile/ai-keys/{connection_id}`: works while keys are not allowed too, so that one can always be taken back. DELETE /v1/profile/ai-keys/{connection_id}"""
        return self._call("DELETE", f"/v1/profile/ai-keys/{_part(connection_id)}", {}, None, headers)[0]

    def remove_project_reference(self, project_id, reference_id, *, headers=None):
        """Remove project reference. DELETE /v1/projects/{project_id}/references/{reference_id}"""
        return self._call("DELETE", f"/v1/projects/{_part(project_id)}/references/{_part(reference_id)}", {}, None, headers)[0]

    def remove_task_dependency(self, dependency_id, *, headers=None):
        """Remove task dependency. DELETE /v1/task-dependencies/{dependency_id}"""
        return self._call("DELETE", f"/v1/task-dependencies/{_part(dependency_id)}", {}, None, headers)[0]

    def remove_task_reference(self, task_id, reference_id, *, headers=None):
        """Remove task reference. DELETE /v1/tasks/{task_id}/references/{reference_id}"""
        return self._call("DELETE", f"/v1/tasks/{_part(task_id)}/references/{_part(reference_id)}", {}, None, headers)[0]

    def remove_typed_link(self, workspace_id, *, from_kind=None, from_id=None, to_kind=None, to_id=None, relation=None, headers=None):
        """Takes a typed link away. DELETE /v1/workspaces/{workspace_id}/typed-links"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/typed-links", {"from_kind": from_kind, "from_id": from_id, "to_kind": to_kind, "to_id": to_id, "relation": relation}, None, headers)[0]

    def remove_workspace_member(self, workspace_id, user_id, *, headers=None):
        """Remove workspace member. DELETE /v1/workspaces/{workspace_id}/members/{user_id}"""
        return self._call("DELETE", f"/v1/workspaces/{_part(workspace_id)}/members/{_part(user_id)}", {}, None, headers)[0]

    def rendered_preview_pdf(self, artifact_id, *, headers=None):
        """The layout-accurate PDF of an Office file, once its conversion is done. GET /v1/artifacts/{artifact_id}/rendered-preview
        Returns bytes.
        """
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/rendered-preview", {}, None, headers)[0]

    def rendered_preview_status(self, artifact_id, *, headers=None):
        """Rendered preview status. GET /v1/artifacts/{artifact_id}/rendered-preview/status"""
        return self._call("GET", f"/v1/artifacts/{_part(artifact_id)}/rendered-preview/status", {}, None, headers)[0]

    def reopen_milestone(self, milestone_id, *, headers=None):
        """Reopen milestone. POST /v1/milestones/{milestone_id}/reopen"""
        return self._call("POST", f"/v1/milestones/{_part(milestone_id)}/reopen", {}, None, headers)[0]

    def request_artifact_review(self, artifact_id, body, *, idempotency_key=None, headers=None):
        """Asks a matched owner to review a file (V0.3.15). POST /v1/artifacts/{artifact_id}/review-requests
        body: user_id, note?
        """
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/review-requests", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def resend_connector_webhook_delivery(self, source_id, delivery_id, *, headers=None):
        """Sends a delivery to a connector again (writers). POST /v1/connectors/{source_id}/webhook/deliveries/{delivery_id}/resend"""
        return self._call("POST", f"/v1/connectors/{_part(source_id)}/webhook/deliveries/{_part(delivery_id)}/resend", {}, None, headers)[0]

    def resend_repository_webhook_delivery(self, source_id, delivery_id, *, headers=None):
        """Sends a delivery to a repository again (writers). POST /v1/repositories/{source_id}/webhook/deliveries/{delivery_id}/resend"""
        return self._call("POST", f"/v1/repositories/{_part(source_id)}/webhook/deliveries/{_part(delivery_id)}/resend", {}, None, headers)[0]

    def reset_setting(self, key, *, headers=None):
        """Restores a setting's server default. DELETE /v1/system/settings/{key}"""
        return self._call("DELETE", f"/v1/system/settings/{_part(key)}", {}, None, headers)[0]

    def resolve_search_feedback(self, workspace_id, feedback_id, body, *, headers=None):
        """Resolve search feedback. POST /v1/workspaces/{workspace_id}/search-feedback/{feedback_id}/resolve
        body: resolution, target_id?, note?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search-feedback/{_part(feedback_id)}/resolve", {}, body, headers)[0]

    def restore_artifact_version(self, artifact_id, version, *, headers=None):
        """Makes an earlier version of a file its current content again, as a new version (V0.3.8). POST /v1/artifacts/{artifact_id}/versions/{version}/restore"""
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/versions/{_part(version)}/restore", {}, None, headers)[0]

    def restore_project(self, project_id, *, headers=None):
        """Restore project. POST /v1/projects/{project_id}/restore"""
        return self._call("POST", f"/v1/projects/{_part(project_id)}/restore", {}, None, headers)[0]

    def restore_revision(self, card_id, revision, *, headers=None):
        """Restore revision. POST /v1/memory-cards/{card_id}/revisions/{revision}/restore"""
        return self._call("POST", f"/v1/memory-cards/{_part(card_id)}/revisions/{_part(revision)}/restore", {}, None, headers)[0]

    def restore_trash_item(self, workspace_id, trash_id, *, headers=None):
        """Puts an item back under its own id. POST /v1/workspaces/{workspace_id}/trash/{trash_id}/restore"""
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/trash/{_part(trash_id)}/restore", {}, None, headers)[0]

    def resume_recurring_task(self, recurring_id, *, headers=None):
        """Resume recurring task. POST /v1/recurring-tasks/{recurring_id}/resume"""
        return self._call("POST", f"/v1/recurring-tasks/{_part(recurring_id)}/resume", {}, None, headers)[0]

    def retract_project_update(self, update_id, *, headers=None):
        """Retracts an update: it leaves the default list and stays on record. POST /v1/project-updates/{update_id}/retract"""
        return self._call("POST", f"/v1/project-updates/{_part(update_id)}/retract", {}, None, headers)[0]

    def retry_job(self, job_id, *, headers=None):
        """Runs a failed job again (V0.11.246): its one file or the whole workspace; since V0.12.144 also a sync, or the passages of a workspace that have no search vector yet. POST /v1/system/jobs/{job_id}/retry"""
        return self._call("POST", f"/v1/system/jobs/{_part(job_id)}/retry", {}, None, headers)[0]

    def review_ownership_assign(self, workspace_id, body, *, headers=None):
        """Assign. PUT /v1/workspaces/{workspace_id}/review-assignment
        body: kind, id, reviewer_user_id?, next_review_at?
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/review-assignment", {}, body, headers)[0]

    def review_ownership_complete(self, workspace_id, body, *, headers=None):
        """Records that the item was reviewed now. POST /v1/workspaces/{workspace_id}/review-assignment/complete
        body: kind, id, next_review_at?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/review-assignment/complete", {}, body, headers)[0]

    def review_queue(self, workspace_id, *, headers=None):
        """Review queue. GET /v1/workspaces/{workspace_id}/review"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/review", {}, None, headers)[0]

    def revoke_invitation(self, invitation_id, *, headers=None):
        """Withdraws a pending invitation; administrators of its target only. DELETE /v1/invitations/{invitation_id}"""
        return self._call("DELETE", f"/v1/invitations/{_part(invitation_id)}", {}, None, headers)[0]

    def revoke_token(self, token_id, *, headers=None):
        """Revoke token. DELETE /v1/profile/tokens/{token_id}"""
        return self._call("DELETE", f"/v1/profile/tokens/{_part(token_id)}", {}, None, headers)[0]

    def rotate_secret(self, endpoint_id, *, headers=None):
        """Rotate secret. POST /v1/outbound-endpoints/{endpoint_id}/secret"""
        return self._call("POST", f"/v1/outbound-endpoints/{_part(endpoint_id)}/secret", {}, None, headers)[0]

    def run_maintenance(self, *, headers=None):
        """Runs a maintenance pass now, including the steps that normally run less often (retrying failed indexing, sweeping untracked files). POST /v1/system/maintenance/run"""
        return self._call("POST", f"/v1/system/maintenance/run", {}, None, headers)[0]

    def run_search_checks(self, workspace_id, *, headers=None):
        """Searches every question as the search page would and keeps the place of its file. POST /v1/workspaces/{workspace_id}/search-checks/run"""
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search-checks/run", {}, None, headers)[0]

    def save_organization_template(self, organization_id, body, *, headers=None):
        """Saves a template file as the next version of its id. PUT /v1/organizations/{organization_id}/templates
        body: definition, note?
        """
        return self._call("PUT", f"/v1/organizations/{_part(organization_id)}/templates", {}, body, headers)[0]

    def save_own_ai_key(self, connection_id, body, *, headers=None):
        """`PUT /v1/profile/ai-keys/{connection_id}`: tries the key at the provider and keeps it unless it is refused. PUT /v1/profile/ai-keys/{connection_id}
        body: api_key
        """
        return self._call("PUT", f"/v1/profile/ai-keys/{_part(connection_id)}", {}, body, headers)[0]

    def search_all_workspaces(self, body, *, headers=None):
        """Searches every workspace the caller can read and merges what they find. POST /v1/search
        body: query, workspace_ids?, lifecycle_statuses?, artifact_types?, languages?, modified_after?, modified_before?, memory_cards?, limit?
        """
        return self._call("POST", f"/v1/search", {}, body, headers)[0]

    def search_counts(self, workspace_id, body, *, headers=None):
        """How many results each value of a filter would give. POST /v1/workspaces/{workspace_id}/search/counts
        body: query, artifact_types?, languages?, source_ids?, limit?, lifecycle_statuses?, folder_id?, modified_after?, modified_before?, author?, document_after?, document_before?, label_id?, name?, has?, artifact_id?, exact?, typing?, sort?, remember?, similar?, except_artifact_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search/counts", {}, body, headers)[0]

    def search_health(self, workspace_id, *, headers=None):
        """What the workspace searched for and did not find, for those who run it (V0.14.143). GET /v1/workspaces/{workspace_id}/search/health"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search/health", {}, None, headers)[0]

    def search_history(self, workspace_id, *, headers=None):
        """The caller's own recent and frequent searches. GET /v1/workspaces/{workspace_id}/search/history"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search/history", {}, None, headers)[0]

    def search_memory_cards(self, workspace_id, body, *, headers=None):
        """Search memory cards. POST /v1/workspaces/{workspace_id}/memory-cards/search
        body: query
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/memory-cards/search", {}, body, headers)[0]

    def search_obstacles(self, workspace_id, body, *, headers=None):
        """What kept a search from finding anything: the filters and words that, dropped alone, give results. POST /v1/workspaces/{workspace_id}/search/obstacles
        body: query, artifact_types?, languages?, source_ids?, limit?, lifecycle_statuses?, folder_id?, modified_after?, modified_before?, author?, document_after?, document_before?, label_id?, name?, has?, artifact_id?, exact?, typing?, sort?, remember?, similar?, except_artifact_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search/obstacles", {}, body, headers)[0]

    def search_symbols(self, workspace_id, *, q=None, headers=None):
        """Where code symbols are defined in the workspace's indexed code: names that contain `q`, exact matches first. GET /v1/workspaces/{workspace_id}/symbols"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/symbols", {"q": q}, None, headers)[0]

    def search_workspace(self, workspace_id, body, *, headers=None):
        """Search workspace. POST /v1/workspaces/{workspace_id}/search
        body: query, artifact_types?, languages?, source_ids?, limit?, lifecycle_statuses?, folder_id?, modified_after?, modified_before?, author?, document_after?, document_before?, label_id?, name?, has?, artifact_id?, exact?, typing?, sort?, remember?, similar?, except_artifact_id?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search", {}, body, headers)[0]

    def send_digest_now(self, id, *, headers=None):
        """Runs the destination's digests now, under the same once-a-day ledger as the scheduled pass. POST /v1/chat-destinations/{id}/digest"""
        return self._call("POST", f"/v1/chat-destinations/{_part(id)}/digest", {}, None, headers)[0]

    def set_access_policy(self, workspace_id, body, *, headers=None):
        """Only the owner chooses the policy (a system administrator who is not the owner acts as an administrator here and is refused, see the access matrix test). PUT /v1/workspaces/{workspace_id}/access-policy
        body: policy
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/access-policy", {}, body, headers)[0]

    def set_app_admin(self, user_id, body, *, headers=None):
        """Set app admin. PUT /v1/system/users/{user_id}/app-admin
        body: enabled
        """
        return self._call("PUT", f"/v1/system/users/{_part(user_id)}/app-admin", {}, body, headers)[0]

    def set_artifact_decision(self, artifact_id, body, *, headers=None):
        """A writer sets what a file says as a decision: its status, when it was decided and by whom. PUT /v1/artifacts/{artifact_id}/decision
        body: status, decided_on?, deciders?, superseded_by_artifact_id?
        """
        return self._call("PUT", f"/v1/artifacts/{_part(artifact_id)}/decision", {}, body, headers)[0]

    def set_artifact_kind(self, artifact_id, body, *, headers=None):
        """A writer says what kind of document a file is. PUT /v1/artifacts/{artifact_id}/kind
        body: kind
        """
        return self._call("PUT", f"/v1/artifacts/{_part(artifact_id)}/kind", {}, body, headers)[0]

    def set_artifact_labels(self, artifact_id, body, *, headers=None):
        """Replaces the labels on a file (at most ten). PUT /v1/artifacts/{artifact_id}/labels
        body: label_ids
        """
        return self._call("PUT", f"/v1/artifacts/{_part(artifact_id)}/labels", {}, body, headers)[0]

    def set_connector_token(self, source_id, body, *, headers=None):
        """Replaces the token. PUT /v1/connectors/{source_id}/token
        body: token
        """
        return self._call("PUT", f"/v1/connectors/{_part(source_id)}/token", {}, body, headers)[0]

    def set_digest_settings(self, workspace_id, body, *, headers=None):
        """Set digest settings. PUT /v1/workspaces/{workspace_id}/digests
        body: enabled
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/digests", {}, body, headers)[0]

    def set_guest_expiry(self, workspace_id, user_id, body, *, headers=None):
        """Gives a guest an end date, renews it, or removes it. PUT /v1/workspaces/{workspace_id}/guests/{user_id}/expiry
        body: expires_at?
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/guests/{_part(user_id)}/expiry", {}, body, headers)[0]

    def set_notification_preference(self, body, *, headers=None):
        """Set notification preference. PUT /v1/profile/notification-preferences
        body: kind, channel
        """
        return self._call("PUT", f"/v1/profile/notification-preferences", {}, body, headers)[0]

    def set_onboarding_dismissed(self, workspace_id, body, *, headers=None):
        """Hides the checklist for the caller, or brings it back. PUT /v1/workspaces/{workspace_id}/onboarding
        body: dismissed
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/onboarding", {}, body, headers)[0]

    def set_policy(self, workspace_id, body, *, headers=None):
        """Turns independent review on or off. PUT /v1/workspaces/{workspace_id}/approval-policy
        body: independent_review
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/approval-policy", {}, body, headers)[0]

    def set_read_only(self, body, *, headers=None):
        """Turns the mode on or off. PUT /v1/system/read-only
        body: on, reason?, until?
        """
        return self._call("PUT", f"/v1/system/read-only", {}, body, headers)[0]

    def set_repository_deploy_key(self, source_id, body, *, headers=None):
        """Replaces the deploy key (and, when given, the pinned host key) of an `ssh` repository. PUT /v1/repositories/{source_id}/deploy-key
        body: deploy_key, host_key?
        """
        return self._call("PUT", f"/v1/repositories/{_part(source_id)}/deploy-key", {}, body, headers)[0]

    def set_repository_token(self, source_id, body, *, headers=None):
        """Replaces the token of a remote repository. PUT /v1/repositories/{source_id}/token
        body: token, username?
        """
        return self._call("PUT", f"/v1/repositories/{_part(source_id)}/token", {}, body, headers)[0]

    def set_saved_search_sharing(self, search_id, body, *, headers=None):
        """Set saved search sharing. PUT /v1/saved-searches/{search_id}/sharing
        body: shared
        """
        return self._call("PUT", f"/v1/saved-searches/{_part(search_id)}/sharing", {}, body, headers)[0]

    def set_search_alert(self, search_id, body, *, headers=None):
        """Turns the caller's own alert on a saved search on or off. PUT /v1/saved-searches/{search_id}/alert
        body: on
        """
        return self._call("PUT", f"/v1/saved-searches/{_part(search_id)}/alert", {}, body, headers)[0]

    def set_system_admin(self, user_id, body, *, headers=None):
        """Set system admin. PUT /v1/system/users/{user_id}/system-admin
        body: enabled
        """
        return self._call("PUT", f"/v1/system/users/{_part(user_id)}/system-admin", {}, body, headers)[0]

    def set_task_labels(self, task_id, body, *, headers=None):
        """Replaces the labels on a task (at most ten). PUT /v1/tasks/{task_id}/labels
        body: label_ids
        """
        return self._call("PUT", f"/v1/tasks/{_part(task_id)}/labels", {}, body, headers)[0]

    def set_task_view_sharing(self, view_id, body, *, headers=None):
        """Set task view sharing. PUT /v1/task-views/{view_id}/sharing
        body: shared
        """
        return self._call("PUT", f"/v1/task-views/{_part(view_id)}/sharing", {}, body, headers)[0]

    def set_task_watch(self, task_id, body, *, headers=None):
        """Follow a task (`watching`), stop the optional notices (`muted`) or go back to the default (`default`). PUT /v1/tasks/{task_id}/watch
        body: mode
        """
        return self._call("PUT", f"/v1/tasks/{_part(task_id)}/watch", {}, body, headers)[0]

    def set_token_workspaces(self, token_id, body, *, headers=None):
        """Limits a token you own to chosen workspaces, replacing an earlier choice. PUT /v1/profile/tokens/{token_id}/workspaces
        body: workspace_ids
        """
        return self._call("PUT", f"/v1/profile/tokens/{_part(token_id)}/workspaces", {}, body, headers)[0]

    def set_workspace_archived(self, workspace_id, body, *, headers=None):
        """Archives a workspace (kept whole, read-only) or restores it. PUT /v1/workspaces/{workspace_id}/archive
        body: archived
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/archive", {}, body, headers)[0]

    def slow_statements(self, *, headers=None):
        """The statements that took the most time today, without their values (V0.12.189). GET /v1/system/slow-statements"""
        return self._call("GET", f"/v1/system/slow-statements", {}, None, headers)[0]

    def snooze_review_item(self, workspace_id, body, *, headers=None):
        """Hides an item from the caller's review list until a date (V0.3.10). PUT /v1/workspaces/{workspace_id}/review/snoozes
        body: kind, id, until
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/review/snoozes", {}, body, headers)[0]

    def stop_embedding(self, workspace_id, body, *, headers=None):
        """Stop embedding. PUT /v1/workspaces/{workspace_id}/embedding
        body: stopped
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/embedding", {}, body, headers)[0]

    def stop_recurring_task(self, recurring_id, *, headers=None):
        """Stop recurring task. POST /v1/recurring-tasks/{recurring_id}/stop"""
        return self._call("POST", f"/v1/recurring-tasks/{_part(recurring_id)}/stop", {}, None, headers)[0]

    def submit_search_feedback(self, workspace_id, body, *, headers=None):
        """Sends a question or a result to the people who can improve the evidence. POST /v1/workspaces/{workspace_id}/search-feedback
        body: kind, query, artifact_id?, note?
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/search-feedback", {}, body, headers)[0]

    def suggest_glossary_terms(self, workspace_id, *, headers=None):
        """Proposes terms from the approved brief's vocabulary and from memory cards titled like a name. POST /v1/workspaces/{workspace_id}/glossary/suggest"""
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/glossary/suggest", {}, None, headers)[0]

    def suggest_mentions(self, workspace_id, *, q=None, headers=None):
        """Suggestions for an `@mention` in a comment: members of this workspace only, for the people who can comment, a few at a time. GET /v1/workspaces/{workspace_id}/mention-suggestions"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/mention-suggestions", {"q": q}, None, headers)[0]

    def suggest_search(self, workspace_id, *, q=None, headers=None):
        """What to try when a search finds nothing: the closest file or symbol name in the workspace. GET /v1/workspaces/{workspace_id}/search/suggestion"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/search/suggestion", {"q": q}, None, headers)[0]

    def summarize_repository(self, source_id, *, headers=None):
        """Generates and keeps an AI summary of the repository. POST /v1/repositories/{source_id}/summary"""
        return self._call("POST", f"/v1/repositories/{_part(source_id)}/summary", {}, None, headers)[0]

    def support_bundle(self, *, headers=None):
        """Support bundle. GET /v1/system/support-bundle
        Returns bytes.
        """
        return self._call("GET", f"/v1/system/support-bundle", {}, None, headers)[0]

    def symbol_usages(self, workspace_id, *, q=None, headers=None):
        """The files that name a symbol outside its definition, with their first lines that do. GET /v1/workspaces/{workspace_id}/symbols/usages"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/symbols/usages", {"q": q}, None, headers)[0]

    def sync_connector(self, source_id, *, headers=None):
        """Sync connector. POST /v1/connectors/{source_id}/sync"""
        return self._call("POST", f"/v1/connectors/{_part(source_id)}/sync", {}, None, headers)[0]

    def sync_repository(self, source_id, *, headers=None):
        """Sync repository. POST /v1/repositories/{source_id}/sync"""
        return self._call("POST", f"/v1/repositories/{_part(source_id)}/sync", {}, None, headers)[0]

    def system_get_settings(self, *, headers=None):
        """Get settings. GET /v1/system/settings"""
        return self._call("GET", f"/v1/system/settings", {}, None, headers)[0]

    def system_jobs(self, *, status=None, limit=None, cursor=None, headers=None):
        """Jobs. GET /v1/system/jobs
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/system/jobs", {"status": status, "limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/system/jobs", {"status": status, "limit": limit, "cursor": cursor}, None, headers)[0]

    def system_logs(self, *, level=None, audit=None, category=None, workspace=None, q=None, after=None, limit=None, day=None, headers=None):
        """Logs. GET /v1/system/logs"""
        return self._call("GET", f"/v1/system/logs", {"level": level, "audit": audit, "category": category, "workspace": workspace, "q": q, "after": after, "limit": limit, "day": day}, None, headers)[0]

    def system_metrics(self, *, headers=None):
        """The System counters in OpenMetrics text, for a monitoring system to scrape. GET /v1/system/metrics
        Returns bytes.
        """
        return self._call("GET", f"/v1/system/metrics", {}, None, headers)[0]

    def system_overview(self, *, headers=None):
        """Overview. GET /v1/system/overview
        Returns bytes.
        """
        return self._call("GET", f"/v1/system/overview", {}, None, headers)[0]

    def system_update_settings(self, body, *, headers=None):
        """Update settings. PUT /v1/system/settings
        body: enabled_model_ids?, default_model_id?, agent_mode?, model_roles?, guardrails?, instructions?, knowledge_workspace_id?, preference_defaults?, welcome?, expected_version
        """
        return self._call("PUT", f"/v1/system/settings", {}, body, headers)[0]

    def system_usage(self, *, days=None, headers=None):
        """CAIRN's usage and health (V0.9.102) over 7 or 30 days: runs, tokens, failures, fallbacks, steps and time for each organization, workspace and model. GET /v1/system/usage"""
        return self._call("GET", f"/v1/system/usage", {"days": days}, None, headers)[0]

    def template_detail(self, template_id, *, headers=None):
        """A template of the catalogue as a person looks at it before choosing it (V0.2.177): what it arranges and names. GET /v1/templates/{template_id}"""
        return self._call("GET", f"/v1/templates/{_part(template_id)}", {}, None, headers)[0]

    def test_destination(self, id, *, headers=None):
        """Sends a short test message (no workspace content) so an administrator can see it arrive. POST /v1/chat-destinations/{id}/test"""
        return self._call("POST", f"/v1/chat-destinations/{_part(id)}/test", {}, None, headers)[0]

    def test_endpoint(self, endpoint_id, *, headers=None):
        """Queues a `ping` for one endpoint so its owner can see a delivery arrive. POST /v1/outbound-endpoints/{endpoint_id}/test"""
        return self._call("POST", f"/v1/outbound-endpoints/{_part(endpoint_id)}/test", {}, None, headers)[0]

    def test_mail(self, body=None, *, headers=None):
        """Queues a test mail to the caller, or to the address given, and answers at once: the result is on the outbox entry. POST /v1/system/mail/test
        body: to?
        """
        return self._call("POST", f"/v1/system/mail/test", {}, body, headers)[0]

    def toggle_task_checklist_item(self, item_id, body, *, headers=None):
        """Toggle task checklist item. PUT /v1/task-checklist/{item_id}
        body: completed
        """
        return self._call("PUT", f"/v1/task-checklist/{_part(item_id)}", {}, body, headers)[0]

    def token_inventory(self, *, headers=None):
        """Every live token on the server with its owner, scope, expiry, last use and workspaces: the access inventory. GET /v1/system/tokens"""
        return self._call("GET", f"/v1/system/tokens", {}, None, headers)[0]

    def transfer_organization_ownership(self, organization_id, body, *, headers=None):
        """Hands an organization to another member. POST /v1/organizations/{organization_id}/transfer-ownership
        body: user_id
        """
        return self._call("POST", f"/v1/organizations/{_part(organization_id)}/transfer-ownership", {}, body, headers)[0]

    def transfer_workspace_ownership(self, workspace_id, body, *, headers=None):
        """Hands a workspace to another member. POST /v1/workspaces/{workspace_id}/transfer-ownership
        body: user_id
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/transfer-ownership", {}, body, headers)[0]

    def unlock_user(self, user_id, *, headers=None):
        """Lifts a sign-in lockout of a user's account, from every address. POST /v1/system/users/{user_id}/unlock"""
        return self._call("POST", f"/v1/system/users/{_part(user_id)}/unlock", {}, None, headers)[0]

    def update_artifact(self, artifact_id, body, *, headers=None):
        """Update artifact. PUT /v1/artifacts/{artifact_id}
        body: title
        """
        return self._call("PUT", f"/v1/artifacts/{_part(artifact_id)}", {}, body, headers)[0]

    def update_artifact_comment(self, comment_id, body, *, headers=None):
        """Update artifact comment. PUT /v1/comments/{comment_id}
        body: body
        """
        return self._call("PUT", f"/v1/comments/{_part(comment_id)}", {}, body, headers)[0]

    def update_artifact_lifecycle(self, artifact_id, body, *, headers=None):
        """Update artifact lifecycle. PUT /v1/artifacts/{artifact_id}/lifecycle
        body: status, owner_user_id?, review_note?, superseded_by_artifact_id?
        """
        return self._call("PUT", f"/v1/artifacts/{_part(artifact_id)}/lifecycle", {}, body, headers)[0]

    def update_collaboration_task(self, task_id, body, *, headers=None):
        """Update collaboration task. PUT /v1/tasks/{task_id}
        body: title, description?, status?, state_id?, priority?, assignee_user_id?, artifact_id?, project_id?, milestone_id?, parent_task_id?, expected_version?, references?, due_at?
        """
        return self._call("PUT", f"/v1/tasks/{_part(task_id)}", {}, body, headers)[0]

    def update_destination(self, id, body, *, headers=None):
        """Update destination. PUT /v1/chat-destinations/{id}
        body: name?, digests?, enabled?
        """
        return self._call("PUT", f"/v1/chat-destinations/{_part(id)}", {}, body, headers)[0]

    def update_endpoint(self, endpoint_id, body, *, headers=None):
        """Update endpoint. PUT /v1/outbound-endpoints/{endpoint_id}
        body: name?, events?, enabled?
        """
        return self._call("PUT", f"/v1/outbound-endpoints/{_part(endpoint_id)}", {}, body, headers)[0]

    def update_index_exclusions(self, workspace_id, body, *, headers=None):
        """Update index exclusions. PUT /v1/workspaces/{workspace_id}/index-exclusions
        body: patterns
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/index-exclusions", {}, body, headers)[0]

    def update_memory_card(self, card_id, body, *, headers=None):
        """Update memory card. PUT /v1/memory-cards/{card_id}
        body: title, body_markdown, source, confidence?, citations?, expected_revision?
        """
        return self._call("PUT", f"/v1/memory-cards/{_part(card_id)}", {}, body, headers)[0]

    def update_milestone(self, milestone_id, body, *, headers=None):
        """Update milestone. PUT /v1/milestones/{milestone_id}
        body: name, description?, due_date?, completion_rule?
        """
        return self._call("PUT", f"/v1/milestones/{_part(milestone_id)}", {}, body, headers)[0]

    def update_organization(self, organization_id, body, *, headers=None):
        """Update organization. PUT /v1/organizations/{organization_id}
        body: name, description?, icon?
        """
        return self._call("PUT", f"/v1/organizations/{_part(organization_id)}", {}, body, headers)[0]

    def update_profile(self, body, *, headers=None):
        """Update profile. PUT /v1/profile
        body: display_name?, time_zone?
        """
        return self._call("PUT", f"/v1/profile", {}, body, headers)[0]

    def update_project(self, project_id, body, *, headers=None):
        """Update project. PUT /v1/projects/{project_id}
        body: name, goal?, status?, owner_user_id?, target_date?
        """
        return self._call("PUT", f"/v1/projects/{_part(project_id)}", {}, body, headers)[0]

    def update_recurring_task(self, recurring_id, body, *, headers=None):
        """Update recurring task. PUT /v1/recurring-tasks/{recurring_id}
        body: title, description?, priority?, assignee_user_id?, project_id?, due_after_days?, schedule, missed_policy?, paused?
        """
        return self._call("PUT", f"/v1/recurring-tasks/{_part(recurring_id)}", {}, body, headers)[0]

    def update_repository(self, source_id, body, *, headers=None):
        """Update repository. PUT /v1/repositories/{source_id}
        body: name?, branch?, include?, exclude?, force?
        """
        return self._call("PUT", f"/v1/repositories/{_part(source_id)}", {}, body, headers)[0]

    def update_search_language(self, workspace_id, body, *, headers=None):
        """Update search language. PUT /v1/workspaces/{workspace_id}/search-language
        body: language
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/search-language", {}, body, headers)[0]

    def update_task_comment(self, comment_id, body, *, headers=None):
        """Update task comment. PUT /v1/task-comments/{comment_id}
        body: body
        """
        return self._call("PUT", f"/v1/task-comments/{_part(comment_id)}", {}, body, headers)[0]

    def update_task_label(self, label_id, body, *, headers=None):
        """Update task label. PUT /v1/task-labels/{label_id}
        body: name, color?
        """
        return self._call("PUT", f"/v1/task-labels/{_part(label_id)}", {}, body, headers)[0]

    def update_task_view(self, view_id, body, *, headers=None):
        """Update task view. PUT /v1/task-views/{view_id}
        body: name, query?
        """
        return self._call("PUT", f"/v1/task-views/{_part(view_id)}", {}, body, headers)[0]

    def update_text_recognition(self, workspace_id, body, *, headers=None):
        """Update text recognition. PUT /v1/workspaces/{workspace_id}/text-recognition
        body: languages
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/text-recognition", {}, body, headers)[0]

    def update_workflow_state(self, state_id, body, *, headers=None):
        """Update workflow state. PUT /v1/workflow-states/{state_id}
        body: name, category
        """
        return self._call("PUT", f"/v1/workflow-states/{_part(state_id)}", {}, body, headers)[0]

    def update_workspace(self, workspace_id, body, *, headers=None):
        """Update workspace. PUT /v1/workspaces/{workspace_id}
        body: name
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}", {}, body, headers)[0]

    def update_workspace_color(self, workspace_id, body, *, headers=None):
        """Chooses the main colour of the workspace, applied to its highlights. PUT /v1/workspaces/{workspace_id}/color
        body: color?
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/color", {}, body, headers)[0]

    def update_workspace_icon(self, workspace_id, body, *, headers=None):
        """Chooses the icon shown for the workspace. PUT /v1/workspaces/{workspace_id}/icon
        body: icon?
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/icon", {}, body, headers)[0]

    def update_workspace_template(self, workspace_id, body, *, headers=None):
        """Chooses the workspace's template, or returns it to the default. PUT /v1/workspaces/{workspace_id}/template
        body: template_id?, overrides?
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/template", {}, body, headers)[0]

    def upload_artifact(self, workspace_id, body, *, idempotency_key=None, headers=None):
        """Upload artifact. POST /v1/workspaces/{workspace_id}/artifacts/upload
        body: bytes
        """
        return self._call("POST", f"/v1/workspaces/{_part(workspace_id)}/artifacts/upload", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def upload_artifact_version(self, artifact_id, body, *, idempotency_key=None, headers=None):
        """Uploads a new version of a file into the same artifact. POST /v1/artifacts/{artifact_id}/versions
        body: bytes
        """
        return self._call("POST", f"/v1/artifacts/{_part(artifact_id)}/versions", {}, body, {"Idempotency-Key": idempotency_key, **(headers or {})})[0]

    def upload_part(self, workspace_id, upload_id, body, *, offset=None, headers=None):
        """Adds the next part. PUT /v1/workspaces/{workspace_id}/uploads/{upload_id}
        body: bytes
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/uploads/{_part(upload_id)}", {"offset": offset}, body, headers)[0]

    def upload_progress(self, workspace_id, upload_id, *, headers=None):
        """Upload progress. GET /v1/workspaces/{workspace_id}/uploads/{upload_id}"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/uploads/{_part(upload_id)}", {}, None, headers)[0]

    def upsert_organization_member(self, organization_id, body, *, headers=None):
        """Upsert organization member. PUT /v1/organizations/{organization_id}/members
        body: email, role
        """
        return self._call("PUT", f"/v1/organizations/{_part(organization_id)}/members", {}, body, headers)[0]

    def upsert_workspace_member(self, workspace_id, body, *, headers=None):
        """Upsert workspace member. PUT /v1/workspaces/{workspace_id}/members
        body: email, role
        """
        return self._call("PUT", f"/v1/workspaces/{_part(workspace_id)}/members", {}, body, headers)[0]

    def verify_audit(self, *, headers=None):
        """`GET /v1/system/audit/verify`: walks the hash chain of the audit trail and says the first place it does not hold (V0.11.38). GET /v1/system/audit/verify"""
        return self._call("GET", f"/v1/system/audit/verify", {}, None, headers)[0]

    def workspace_activity_calendar(self, workspace_id, *, headers=None):
        """Workspace activity calendar. GET /v1/workspaces/{workspace_id}/activity/calendar"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/activity/calendar", {}, None, headers)[0]

    def workspace_capabilities(self, workspace_id, *, headers=None):
        """Workspace capabilities. GET /v1/workspaces/{workspace_id}/capabilities"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/capabilities", {}, None, headers)[0]

    def workspace_changes(self, workspace_id, *, cursor=None, limit=None, headers=None):
        """What changed in a workspace since a cursor: files, memory cards, tasks and projects, each once with its last change, and what was removed. GET /v1/workspaces/{workspace_id}/changes"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/changes", {"cursor": cursor, "limit": limit}, None, headers)[0]

    def workspace_connections(self, workspace_id, *, kind=None, id=None, headers=None):
        """Workspace connections. GET /v1/workspaces/{workspace_id}/connections"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/connections", {"kind": kind, "id": id}, None, headers)[0]

    def workspace_decisions(self, workspace_id, *, limit=None, cursor=None, headers=None):
        """The decisions of a workspace, each with its status, who decided, what it replaced and what names it (V0.11.297). GET /v1/workspaces/{workspace_id}/decisions
        Without `limit` or `cursor`, yields every entry, reading the next page when it is needed.
        """
        if limit is None and cursor is None:
            return self._each("GET", f"/v1/workspaces/{_part(workspace_id)}/decisions", {"limit": limit, "cursor": cursor}, None, headers)
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/decisions", {"limit": limit, "cursor": cursor}, None, headers)[0]

    def workspace_health(self, workspace_id, *, headers=None):
        """Workspace health. GET /v1/workspaces/{workspace_id}/health"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/health", {}, None, headers)[0]

    def workspace_knowledge_map(self, workspace_id, *, headers=None):
        """Workspace knowledge map. GET /v1/workspaces/{workspace_id}/knowledge-map"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/knowledge-map", {}, None, headers)[0]

    def workspace_metrics(self, workspace_id, *, headers=None):
        """Workspace metrics. GET /v1/workspaces/{workspace_id}/metrics"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/metrics", {}, None, headers)[0]

    def workspace_overview(self, workspace_id, *, headers=None):
        """Workspace overview. GET /v1/workspaces/{workspace_id}/overview"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/overview", {}, None, headers)[0]

    def workspace_template(self, workspace_id, *, headers=None):
        """The template the workspace uses and where it came from. GET /v1/workspaces/{workspace_id}/template"""
        return self._call("GET", f"/v1/workspaces/{_part(workspace_id)}/template", {}, None, headers)[0]
