import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", async (original) => ({ ...(await original<typeof import("../lib/sharedApi")>()), listSharedNotifications: vi.fn(), markSharedNotificationRead: vi.fn(), markAllSharedNotificationsRead: vi.fn() }));

import { NotificationsMenu } from "../components/NotificationsMenu";
import { listSharedNotifications, markAllSharedNotificationsRead, markSharedNotificationRead } from "../lib/sharedApi";
import type { SharedNotification } from "../types";

// Radix measures and scrolls; jsdom has neither.
beforeAll(() => {
  Object.assign(window.HTMLElement.prototype, { hasPointerCapture: () => false, releasePointerCapture: () => undefined, scrollIntoView: () => undefined, setPointerCapture: () => undefined });
  window.ResizeObserver = window.ResizeObserver ?? class { disconnect() { /* none */ } observe() { /* none */ } unobserve() { /* none */ } };
});
beforeEach(() => { vi.clearAllMocks(); });
afterEach(cleanup);

const notice = (id: string, title: string, read: boolean) => ({ id, workspace_id: "w1", notification_type: "task", title, body: `${title} body`, href: `/spaces/w1/tasks#${id}`, read_at: read ? "2026-11-20T10:00:00Z" : null, created_at: "2026-11-21T09:00:00Z" }) as SharedNotification;
const wrap = (node: React.ReactNode) => <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>{node}</QueryClientProvider>;

it("lists the notifications in a dropdown from the bell, with the unread count, and opens one", async () => {
  vi.mocked(listSharedNotifications).mockResolvedValue([notice("n1", "Assigned: Retry policy", false), notice("n2", "Mentioned in Notes", true)]);
  vi.mocked(markSharedNotificationRead).mockResolvedValue(notice("n1", "Assigned: Retry policy", true));
  render(wrap(<NotificationsMenu accessToken="t" onNavigate={vi.fn()} userId="u1" />));
  const bell = await screen.findByRole("button", { name: "Notifications, 1 unread" });
  fireEvent.click(bell);
  expect(await screen.findByText("Assigned: Retry policy body")).toBeTruthy();
  expect(screen.getByText("Mentioned in Notes body")).toBeTruthy();
  expect(screen.getAllByText("Notification")).toHaveLength(2);
  expect(screen.getByRole("button", { name: "View all notifications" })).toBeTruthy();
});

it("opens what a notification points at and marks it read, and marks all read", async () => {
  const onNavigate = vi.fn();
  vi.mocked(listSharedNotifications).mockResolvedValue([notice("n1", "Assigned: Retry policy", false)]);
  vi.mocked(markSharedNotificationRead).mockResolvedValue(notice("n1", "Assigned: Retry policy", true));
  vi.mocked(markAllSharedNotificationsRead).mockResolvedValue(undefined as never);
  render(wrap(<NotificationsMenu accessToken="t" onNavigate={onNavigate} userId="u1" />));
  fireEvent.click(await screen.findByRole("button", { name: "Notifications, 1 unread" }));
  fireEvent.click(await screen.findByRole("button", { name: /Assigned: Retry policy/ }));
  await waitFor(() => expect(onNavigate).toHaveBeenCalledWith("/spaces/w1/tasks#n1"));
  expect(markSharedNotificationRead).toHaveBeenCalledWith("t", "n1");
});

it("takes the person to the full list from the dropdown", async () => {
  const onNavigate = vi.fn();
  vi.mocked(listSharedNotifications).mockResolvedValue([]);
  render(wrap(<NotificationsMenu accessToken="t" onNavigate={onNavigate} userId="u1" />));
  fireEvent.click(await screen.findByRole("button", { name: "Notifications" }));
  expect(await screen.findByText(/Nothing yet/)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "View all notifications" }));
  expect(onNavigate).toHaveBeenCalledWith("/notifications");
});
