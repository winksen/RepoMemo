/** When a backup was made, read from its name (`backup-20261210-101500`, in UTC); the name itself if it says nothing. */
export function backupTime(name: string): string {
  const parts = /^backup-(\d{4})(\d{2})(\d{2})-(\d{2})(\d{2})(\d{2})/.exec(name);
  if (!parts) return name;
  const [year, month, day, hour, minute, second] = parts.slice(1).map(Number);
  return new Date(Date.UTC(year, month - 1, day, hour, minute, second)).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
}
