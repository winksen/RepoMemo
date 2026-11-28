/**
 * CAIRN's loader (V0.9.151): the stones of its icon stack up one by one — the wide stone drops in, the agent's head settles on it, its
 * antenna lights — hold a moment, and fade for the next round. It is drawn in the current colour; with reduced motion it is the finished icon.
 */
export function CairnLoader({ size = 28 }: { size?: number }) {
  return <svg aria-hidden="true" className="shared-cairn-loader" fill="none" height={size} viewBox="0 0 24 24" width={size} xmlns="http://www.w3.org/2000/svg">
    <g stroke="currentColor" strokeLinejoin="round" strokeWidth="1.6">
      <rect className="shared-cairn-loader-base" fill="currentColor" height="6" rx="3" width="16" x="4" y="14" />
      <g className="shared-cairn-loader-head">
        <rect fill="currentColor" height="4.5" rx="2.25" width="8" x="8" y="7.5" />
        <circle cx="10.4" cy="9.9" fill="var(--color-surface)" r="0.95" stroke="none" />
        <circle cx="13.6" cy="9.9" fill="var(--color-surface)" r="0.95" stroke="none" />
      </g>
    </g>
    <g className="shared-cairn-loader-antenna" stroke="currentColor">
      <path d="M12 7.5V5.5" strokeLinecap="round" strokeWidth="1.6" />
      <circle cx="12" cy="4.8" fill="currentColor" r="1.3" stroke="none" />
    </g>
  </svg>;
}
