import { useId } from "react";
import type { IconWeight } from "@phosphor-icons/react";

/**
 * CAIRN's icon (V0.9.147): a cairn of three stacked stones whose top stone is an agent's head, with two eyes and an antenna. It is
 * drawn in the current colour and takes the weight the Phosphor icons take: `fill` where it is the heading, `regular` elsewhere.
 */
export function CairnIcon({ size = 16, weight = "regular", className }: { size?: number | string; weight?: IconWeight; className?: string }) {
  const filled = weight === "fill" || weight === "bold" || weight === "duotone";
  const eyes = useId();
  return <svg aria-hidden="true" className={className} fill="none" height={size} viewBox="0 0 24 24" width={size} xmlns="http://www.w3.org/2000/svg">
    {filled ? <mask id={eyes}><rect fill="#fff" height="24" width="24" /><circle cx="10.4" cy="7.4" fill="#000" r="0.95" /><circle cx="13.6" cy="7.4" fill="#000" r="0.95" /></mask> : null}
    <g fill={filled ? "currentColor" : "none"} mask={filled ? `url(#${eyes})` : undefined} stroke="currentColor" strokeLinejoin="round" strokeWidth="1.6">
      <rect height="5" rx="2.5" width="18" x="3" y="17" />
      <rect height="4.5" rx="2.25" width="13" x="5.5" y="11" />
      <rect height="4.5" rx="2.25" width="8" x="8" y="5" />
    </g>
    {filled ? null : <><circle cx="10.4" cy="7.4" fill="currentColor" r="0.95" /><circle cx="13.6" cy="7.4" fill="currentColor" r="0.95" /></>}
    <path d="M12 5V3" stroke="currentColor" strokeLinecap="round" strokeWidth="1.6" />
    <circle cx="12" cy="2.3" fill="currentColor" r="1.3" />
  </svg>;
}
