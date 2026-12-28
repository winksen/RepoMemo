import { navigate } from "./router";

/** A page's trail: Dashboard, then each step as `[label, address]`; the last one is the page itself and needs no address. */
export function breadcrumbs(...steps: Array<[label: string, href?: string]>) {
  return [["Dashboard", "/"] as [string, string?], ...steps].map(([label, href]) => ({ label, href, onClick: href ? () => navigate(href) : undefined }));
}
