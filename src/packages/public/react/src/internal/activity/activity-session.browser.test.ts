import { browserStorage } from "@interfere/test-config/browser-storage";
import { SessionManager } from "../../tracking/session.js";
import { ActivityMonitor } from "./activity.js";
import { CHECK_INTERVAL_MS, EXPIRE_AFTER_MS, MAX_AGE_MS } from "./timing.js";
import { resetPageLifecycleForTests } from "../page-lifecycle/page-lifecycle.js";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

let monitor: ActivityMonitor;

let session: SessionManager;

beforeEach(() => {
  vi.useFakeTimers();

  vi.setSystemTime(new Date("2026-09-19T12:00:00.000Z"));

  session = new SessionManager();

  monitor = new ActivityMonitor();
});

afterEach(() => {
  monitor.stop();

  resetPageLifecycleForTests();

  vi.useRealTimers();
});

test("pauses an over-age session and rotates on the next input", () => {
  const pause = vi.fn<() => void>();
  const resume = vi.fn<Parameters<typeof monitor.onResume>[0]>();
  const id = session.getSessionId();

  vi.setSystemTime(Date.now() + MAX_AGE_MS + 1000);

  monitor.onPause(pause);

  monitor.onResume(resume);

  monitor.start({
    markActivity: () => session.markActivity(),
    reset: () => session.reset(),
    startedAt: () => session.getSessionStartedAt(),
  });

  vi.advanceTimersByTime(CHECK_INTERVAL_MS);

  expect(pause).toHaveBeenCalledExactlyOnceWith("idle");
  expect(session.getSessionId()).toBe(id);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(session.getSessionId()).not.toBe(id);
  expect(session.getSessionStartedAt()).toBe(Date.now());

  expect(localStorage.getItem("interfere:session_id")).toBe(
    session.getSessionId(),
  );

  expect(resume).toHaveBeenCalledExactlyOnceWith("rotated");
});

test("persists activity updates outside the keepalive window", () => {
  monitor.start({
    markActivity: () => session.markActivity(),
    reset: () => session.reset(),
    startedAt: () => session.getSessionStartedAt(),
  });

  vi.advanceTimersByTime(500);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(localStorage.getItem("interfere:last_activity")).toBe(
    String(Date.now()),
  );

  vi.advanceTimersByTime(2000);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(localStorage.getItem("interfere:last_activity")).toBe(
    String(Date.now()),
  );
});

test("does not persist back-to-back activity inside the keepalive window", () => {
  monitor.start({
    markActivity: () => session.markActivity(),
    reset: () => session.reset(),
    startedAt: () => session.getSessionStartedAt(),
  });

  vi.advanceTimersByTime(500);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  const firstActivity = String(Date.now());

  vi.advanceTimersByTime(1);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(localStorage.getItem("interfere:last_activity")).toBe(firstActivity);
});

test("keeps a restored session whose start time is unknown", () => {
  const id = session.getSessionId();
  const pause = vi.fn<() => void>();

  browserStorage.local.remove("interfere:session_started");

  session = new SessionManager();

  expect(session.getSessionStartedAt()).toBe(0);

  monitor.onPause(pause);

  monitor.start({
    markActivity: () => session.markActivity(),
    reset: () => session.reset(),
    startedAt: () => session.getSessionStartedAt(),
  });

  vi.advanceTimersByTime(CHECK_INTERVAL_MS);

  expect(pause).not.toHaveBeenCalled();
  expect(session.getSessionId()).toBe(id);
});

function startWithSession() {
  monitor.start({
    markActivity: () => session.markActivity(),
    reset: () => session.reset(),
    startedAt: () => session.getSessionStartedAt(),
    lastActivityAt: () => session.getLastActivityAt(),
  });
}

test("keeps an expired session's id for exceptions and skips the paused snapshot", () => {
  const rotate = vi.fn<Parameters<typeof monitor.onRotate>[0]>();

  const exception = vi.fn<Parameters<typeof monitor.onException>[0]>();

  const pausedException =
    vi.fn<Parameters<typeof monitor.onExceptionWhilePaused>[0]>();

  const id = session.getSessionId();

  monitor.onRotate(rotate);

  monitor.onException(exception);

  monitor.onExceptionWhilePaused(pausedException);

  startWithSession();

  globalThis.dispatchEvent(new PageTransitionEvent("pagehide"));

  vi.setSystemTime(Date.now() + 7 * 60 * 60 * 1000);

  monitor.noteException();

  expect(session.getSessionId()).toBe(id);
  expect(exception).toHaveBeenCalledTimes(1);
  expect(pausedException).not.toHaveBeenCalled();
  expect(rotate).not.toHaveBeenCalled();
});

test("still snapshots a paused session within the expiry window", () => {
  const pausedException =
    vi.fn<Parameters<typeof monitor.onExceptionWhilePaused>[0]>();

  monitor.onExceptionWhilePaused(pausedException);

  startWithSession();

  globalThis.dispatchEvent(new PageTransitionEvent("pagehide"));

  vi.setSystemTime(Date.now() + EXPIRE_AFTER_MS - 1000);

  monitor.noteException();

  expect(pausedException).toHaveBeenCalledExactlyOnceWith("hidden");
});

test("does not count exceptions as activity that keeps the session alive", () => {
  const id = session.getSessionId();

  startWithSession();

  vi.setSystemTime(Date.now() + 10 * 60 * 1000);

  monitor.noteException();

  expect(session.getSessionId()).toBe(id);

  vi.setSystemTime(Date.now() + 6 * 60 * 1000);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(session.getSessionId()).not.toBe(id);
});

test("rotates a session past its max age on the next input", () => {
  const id = session.getSessionId();

  startWithSession();

  vi.setSystemTime(Date.now() + MAX_AGE_MS + 1000);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(session.getSessionId()).not.toBe(id);
});

test("reports an input-driven rotation through the rotate handlers before resuming", () => {
  const order: string[] = [];
  const id = session.getSessionId();

  monitor.onRotate((phase) => {
    order.push(`${phase}:${session.getSessionId() === id ? "old" : "new"}`);
  });

  monitor.onResume((reason) => {
    order.push(`resume:${reason}`);
  });

  startWithSession();

  vi.setSystemTime(Date.now() + EXPIRE_AFTER_MS + 1000);

  globalThis.dispatchEvent(new PointerEvent("pointerdown"));

  expect(order).toStrictEqual(["ending:old", "started:new", "resume:rotated"]);
});
