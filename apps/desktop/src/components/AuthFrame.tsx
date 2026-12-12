import type { ReactNode } from "react";
import { ThemeToggle } from "./SharedLayout";

/** One line of the trust list beside a sign-in form: a heading with its icon, and a sentence. */
export type TrustPoint = { icon: ReactNode; title: string; text: string };

/**
 * The frame of the pages that ask who you are or which server (V0.4.45): the brand and an introduction on one side, the form on the
 * other. The sign-in page and the desktop app's connect screen are both made of it, so they look alike and change together.
 */
export function AuthFrame({
  introLabel,
  slogan,
  eyebrow,
  title,
  copy,
  trust,
  aside,
  formLabel,
  children,
}: {
  introLabel: string;
  /** Under a larger brand, in place of the eyebrow and title (the sign-in page). */
  slogan?: string;
  eyebrow?: string;
  title?: string;
  copy: string;
  trust: TrustPoint[];
  /** Below the introduction: what this installation says about itself. */
  aside?: ReactNode;
  formLabel: string;
  children: ReactNode;
}) {
  return (
    <main className="shared-auth-canvas">
      <ThemeToggle className="shared-auth-theme-toggle" />
      <section aria-label={introLabel} className="shared-auth-intro">
        <div className={slogan ? "shared-brand is-large" : "shared-brand"}><img alt="RepoMemo" className="shared-brand-full" src="/RM-logofull.svg" /></div>
        {slogan ? <h1 className="shared-slogan">{slogan}</h1> : null}
        {eyebrow ? <p className="shared-eyebrow">{eyebrow}</p> : null}
        {title ? <h1>{title}</h1> : null}
        <p className="shared-intro-copy">{copy}</p>
        <dl className="shared-trust-list">
          {trust.map((point) => <div key={point.title}><dt>{point.icon} {point.title}</dt><dd>{point.text}</dd></div>)}
        </dl>
        {aside}
      </section>

      <section aria-label={formLabel} className="shared-auth-form-region">
        <div className="shared-auth-form-shell">{children}</div>
      </section>
    </main>
  );
}
