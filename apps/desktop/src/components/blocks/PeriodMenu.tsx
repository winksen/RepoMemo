import { Dropdown } from "../ui/dropdown";

/** Chooses how many days a chart covers; the options are numbers of days. */
export function PeriodMenu({ label = "Period", onChange, periods, value }: { label?: string; onChange: (days: number) => void; periods: readonly number[]; value: number }) {
  return <Dropdown aria-label={label} className="shared-overview-metric" onValueChange={(key) => { if (Number(key) !== value) onChange(Number(key)); }} options={periods.map((days) => ({ label: `Last ${days} days`, value: String(days) }))} value={String(value)} />;
}
