import type { ReactNode } from "react";
import { ThemeToggle } from "./SharedLayout";

/** One line of the trust list beside a form: a heading with its icon, and a sentence. */
export type TrustPoint = { icon: ReactNode; title: string; text: string };

/**
 * The frame of the pages that ask who you are or which server (V0.4.45): with a `title`, the brand and an introduction on one side and
 * the form on the other; without one, the brand above the form, centered. The sign-in page and the desktop app's screens are made of it.
 */
export function AuthFrame({
  introLabel,
  eyebrow,
  title,
  copy,
  trust = [],
  formLabel,
  children,
}: {
  introLabel?: string;
  eyebrow?: string;
  title?: string;
  copy?: string;
  trust?: TrustPoint[];
  formLabel: string;
  children: ReactNode;
}) {
  const brand = <div className="shared-brand"><img alt="RepoMemo" className="shared-brand-full" src="/RM-logofull.svg" /></div>;
  return (
    <main className={title ? "shared-auth-canvas" : "shared-auth-canvas is-centered"}>
      <ThemeToggle className="shared-auth-theme-toggle" />
      {title ? <section aria-label={introLabel} className="shared-auth-intro">
        {brand}
        <p className="shared-eyebrow">{eyebrow}</p>
        <h1>{title}</h1>
        <p className="shared-intro-copy">{copy}</p>
        <dl className="shared-trust-list">
          {trust.map((point) => <div key={point.title}><dt>{point.icon} {point.title}</dt><dd>{point.text}</dd></div>)}
        </dl>
      </section> : null}

      <section aria-label={formLabel} className="shared-auth-form-region">
        <div className="shared-auth-form-shell">{title ? null : brand}{children}</div>
      </section>
    </main>
  );
}
