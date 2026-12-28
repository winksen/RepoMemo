import { Component, Fragment, useEffect, type ErrorInfo, type ReactNode } from "react";
import { getSharedHealth } from "../lib/sharedApi";
import { ErrorScreen } from "./ErrorScreen";
import { CLIENT_VERSION } from "../lib/versionCheck";
import { ShellContent } from "./SharedLayout";
import { Button } from "./ui/button";
import { CopyButton } from "./ui/copy-button";
import { EmptyState } from "./ui/empty-state";

/** Where the panel is drawn: instead of the whole app, in the page area of the shell, or in place of one panel of a page. */
export type CrashScope = "app" | "page" | "panel";

/**
 * A lazily loaded file that is no longer on the server: the page was opened before an update, so its index points at files the new
 * version replaced. The browsers word it differently, and so does the bundler's own error.
 */
export function isMissingChunk(error: unknown): boolean {
  const text = `${error instanceof Error ? `${error.name} ${error.message}` : String(error)}`;
  return /ChunkLoadError|Failed to fetch dynamically imported module|error loading dynamically imported module|Importing a module script failed|Loading chunk [\w-]+ failed/i.test(text);
}

/** What a person copies to report a crash: the message, the page, the version and the time. Nothing from the account or the workspace. */
export function crashDetails(error: unknown, page: string, now: Date = new Date()): string {
  const message = error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  return [
    `Message: ${message}`,
    `Page: ${page}`,
    `Version: ${CLIENT_VERSION}`,
    `Time: ${now.toISOString()}`,
  ].join("\n");
}

interface CrashPanelProps {
  error: unknown;
  onDashboard: () => void;
  onRetry: () => void;
  page: string;
  scope: CrashScope;
}

/** The panel that takes the place of what threw: one sentence on what happened and what can be done. */
export function CrashPanel({ error, onDashboard, onRetry, page, scope }: CrashPanelProps) {
  const missing = isMissingChunk(error);
  // A file also fails to load when the server is gone: asking it says so, on the screen for that (V0.14.227).
  useEffect(() => { if (missing) void getSharedHealth().catch(() => undefined); }, [missing]);
  const title = missing ? "RepoMemo has been updated" : "Something went wrong";
  const description = missing
    ? "A part of this page could not be loaded, usually because RepoMemo was updated while it was open. Reload to get it."
    : scope === "panel"
      ? "This part of the page stopped working. The rest of the page is unaffected."
      : "This page stopped working. Nothing you saved is lost, and the menu still works.";
  const actions = <>
    {missing
      ? <Button onClick={() => window.location.reload()} type="button" variant="main">Reload</Button>
      : <Button onClick={onRetry} type="button" variant="main">Try again</Button>}
    {scope === "panel" ? null : <Button onClick={onDashboard} type="button" variant="secondary">Go to the dashboard</Button>}
    <CopyButton label="Copy details" text="Copy details" value={crashDetails(error, page)} />
  </>;
  // A panel keeps its small place in the page; a whole page gets the full screen.
  return (
    <div className={`rm-crash rm-crash-${scope}`}>
      {scope === "panel"
        ? <div role="alert"><EmptyState action={<div className="rm-crash-actions">{actions}</div>} description={description} title={title} /></div>
        : <ErrorScreen actions={actions} description={description} kind={missing ? "updated" : "crash"} title={title} />}
    </div>
  );
}

interface ErrorBoundaryProps {
  children: ReactNode;
  /** Go to the dashboard; the default reloads at `/dashboard`. */
  onDashboard?: () => void;
  /** Names the page in the copied details, for example `/orgs`. */
  page: string;
  /** When this changes the panel gives way to the children again (the person went to another page). */
  resetKey?: string;
  scope: CrashScope;
}

interface ErrorBoundaryState {
  attempt: number;
  error: unknown;
  failed: boolean;
}

/**
 * Catches what a screen throws while it renders, so one broken page never blanks the app (V0.11.4). The shell wraps its content
 * and each lazily loaded page or panel wraps itself: the sidebar, the top bar and the other panels keep working. *Try again*
 * mounts the children afresh.
 */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { attempt: 0, error: null, failed: false };

  static getDerivedStateFromError(error: unknown): Partial<ErrorBoundaryState> {
    return { error, failed: true };
  }

  componentDidCatch(error: unknown, info: ErrorInfo) {
    console.error(`${this.props.page} stopped working:`, error, info.componentStack);
  }

  componentDidUpdate(previous: ErrorBoundaryProps) {
    if (this.state.failed && previous.resetKey !== this.props.resetKey) this.setState({ error: null, failed: false });
  }

  render() {
    const { children, onDashboard, page, scope } = this.props;
    if (!this.state.failed) return <Fragment key={this.state.attempt}>{children}</Fragment>;
    const panel = (
      <CrashPanel
        error={this.state.error}
        onDashboard={onDashboard ?? (() => window.location.assign("/dashboard"))}
        onRetry={() => this.setState((state) => ({ attempt: state.attempt + 1, error: null, failed: false }))}
        page={page}
        scope={scope}
      />
    );
    // A page's panel is drawn into the shell's page area, so the sidebar and the top bar stay where they are.
    return scope === "page" ? <ShellContent>{panel}</ShellContent> : panel;
  }
}
