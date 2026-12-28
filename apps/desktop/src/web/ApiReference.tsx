import { useMemo, useState } from "react";
import { SharedLayout } from "../components/SharedLayout";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { EmptyState } from "../components/ui/empty-state";
import { PageHeader } from "../components/ui/page-header";
import { SearchField } from "../components/ui/search-field";
import { SegmentedControl } from "../components/ui/segmented-control";
import { SkeletonList } from "../components/ui/skeleton";
import { Table } from "../components/ui/table";
import { Toast } from "../components/ui/toast";
import { openApiKey } from "../lib/queryClient";
import { getApiDescription, type ApiDescription, type ApiOperation, type ApiSchema } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { Organization, SharedSession, SharedWorkspace } from "../types";
import { fieldsOf, namedIn, typeText, type ApiField } from "./apiSchema";
import { apiMessage } from "./format";
import { OrganizationRail } from "./Organization";
import { navigate } from "./router";
import { breadcrumbs } from "./breadcrumbs";

const KINDS = [
  { value: "public", label: "Public", meaning: "Kept for all of 1.x: a script written against them keeps working." },
  { value: "experimental", label: "Experimental", meaning: "Usable, but a minor release may change them; the changelog says so." },
  { value: "internal", label: "Internal", meaning: "Made for RepoMemo's own clients. Do not build on them." },
] as const;

type Route = { method: string; path: string; operation: ApiOperation };

function Fields({ caption, fields }: { caption: string; fields: ApiField[] }) {
  if (!fields.length) return null;
  return <Table>
    <caption className="sr-only">{caption}</caption>
    <thead><tr><th scope="col">Name</th><th scope="col">Type</th><th scope="col">Meaning</th></tr></thead>
    <tbody>{fields.map((field) => <tr key={field.name}><th scope="row"><code>{field.name}</code>{field.required ? <Badge>required</Badge> : null}</th><td><code>{field.type}</code></td><td>{field.description}</td></tr>)}</tbody>
  </Table>;
}

/** A body or an answer: its type, and a table for each named type it is made of. */
function Content({ api, content, title }: { api: ApiDescription; content?: Record<string, { schema?: ApiSchema }>; title: string }) {
  const [kind, held] = Object.entries(content ?? {})[0] ?? [];
  if (!kind) return null;
  const schema = held?.schema;
  return <section className="rm-api-part">
    <h4>{title}: <code>{kind === "application/json" && schema ? typeText(schema) : kind === "*/*" ? "a file or a page" : kind}</code></h4>
    {schema ? namedIn(schema, api).map((name) => <div key={name}>
      <h5><code>{name}</code></h5>
      {api.components.schemas[name]?.description ? <p>{api.components.schemas[name].description}</p> : null}
      {fieldsOf(api.components.schemas[name] ?? {}, api).length ? <Fields caption={name} fields={fieldsOf(api.components.schemas[name], api)} /> : <p><code>{typeText(api.components.schemas[name] ?? {})}</code></p>}
    </div>) : null}
  </section>;
}

function RouteDetail({ api, operation }: { api: ApiDescription; operation: ApiOperation }) {
  const [status, answer] = Object.entries(operation.responses).find(([code]) => code !== "default") ?? ["200", {}];
  const parameters = (operation.parameters ?? []).map((parameter) => ({ name: parameter.name, type: typeText(parameter.schema), required: parameter.required, description: parameter.description }));
  return <div className="rm-api-detail">
    {operation.description ? <p>{operation.description}</p> : null}
    {operation.security?.length === 0 ? <p>Needs no sign-in.</p> : null}
    {parameters.length ? <section className="rm-api-part"><h4>Parameters</h4><Fields caption="Parameters" fields={parameters} /></section> : null}
    <Content api={api} content={operation.requestBody?.content} title="Body" />
    <Content api={api} content={answer.content} title={`Answer ${status}`} />
  </div>;
}

/** `/docs/api`: every route of this server, from the description it serves itself (V0.12.157). Nothing is loaded from elsewhere. */
export function ApiReference({ accessToken, apiAvailable, organizations, session, signOut, workspaces }: {
  accessToken: string; apiAvailable: boolean | null; organizations: Organization[]; session: SharedSession; signOut: () => void; workspaces: SharedWorkspace[];
}) {
  const [api, , query] = useServerState<ApiDescription | null>({ key: openApiKey, fetch: () => getApiDescription(accessToken), initial: null, staleTime: Infinity });
  const [search, setSearch] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const [kind, setKind] = useState<ApiOperation["x-stability"]>("public");
  const sections = useMemo(() => {
    const words = search.toLowerCase().split(/\s+/).filter(Boolean);
    const found = new Map<string, Route[]>();
    for (const [path, methods] of Object.entries(api?.paths ?? {})) for (const [method, operation] of Object.entries(methods)) {
      const text = `${method} ${path} ${operation.summary}`.toLowerCase();
      if (operation["x-stability"] !== kind || !words.every((word) => text.includes(word))) continue;
      const tag = operation.tags[0];
      found.set(tag, [...(found.get(tag) ?? []), { method: method.toUpperCase(), path, operation }]);
    }
    return [...found];
  }, [api, kind, search]);

  return <SharedLayout apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaces={workspaces} />}>
    <section aria-busy={query.isLoading} className="shared-page-content">
      <PageHeader breadcrumb={breadcrumbs(["API reference"])} description={<>Every route of this server. Send a profile token as <code>Authorization: Bearer</code>.</>} title="API reference" />
      <Toast kind="error" message={query.error ? apiMessage(query.error, "The API reference could not be loaded.") : null} />
      <SearchField aria-label="Search the routes" onValueChange={setSearch} placeholder="Search by path or what it does" value={search} />
      <SegmentedControl aria-label="Kind of route" onValueChange={setKind} options={KINDS.map(({ label, value }) => ({ label, value }))} value={kind} />
      <p className="shared-muted-copy">{KINDS.find((entry) => entry.value === kind)?.meaning}</p>
      {!api ? (query.isLoading ? <SkeletonList label="Loading the API reference" rows={8} /> : null) : sections.length ? sections.map(([tag, routes]) => <section className="rm-api-section" key={tag}>
        <h3>{tag}</h3>
        {routes.map(({ method, path, operation }) => <div className="rm-api-route" key={operation.operationId}>
          <Button aria-expanded={open === operation.operationId} onClick={() => setOpen(open === operation.operationId ? null : operation.operationId)} type="button" variant="secondary"><Badge>{method}</Badge><code>{path}</code><span>{operation.summary}</span></Button>
          {open === operation.operationId ? <RouteDetail api={api} operation={operation} /> : null}
        </div>)}
      </section>) : <EmptyState description="Try fewer words." title="No route matches" />}
    </section>
  </SharedLayout>;
}
