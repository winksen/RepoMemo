import { useEffect, useRef } from "react";
import { request } from "../lib/sharedApi";
import { showToast } from "./ui/toast";

/** How long is left to set up two-step sign-in, in words; `null` when nothing is to be said. */
export function reminderWords(status: { enabled: boolean; deadline?: string | null }, now: number = Date.now()): string | null {
  if (status.enabled || !status.deadline) return null;
  const left = Date.parse(status.deadline) - now;
  if (Number.isNaN(left) || left <= 0) return null;
  const days = Math.max(1, Math.ceil(left / 86_400_000));
  return `Two-step sign-in is required. Set it up in your profile within ${days} ${days === 1 ? "day" : "days"}.`;
}

/** Told once at each sign-in, while there is still time (V0.11.33). */
export function TwoStepReminder({ accessToken }: { accessToken: string }) {
  const told = useRef(false);
  useEffect(() => {
    if (told.current) return;
    told.current = true;
    void request<{ enabled: boolean; deadline?: string | null }>("/v1/profile/mfa", {}, accessToken)
      .then((status) => { const words = reminderWords(status); if (words) showToast("warning", words); })
      .catch(() => undefined);
  }, [accessToken]);
  return null;
}
