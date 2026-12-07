import { checkUnhandledBrowserFrame } from "./browser-network-policy.ts";
import type { RequestHandler, WebSocketHandler } from "msw";
import { setupWorker } from "msw/browser";
import { afterAll, beforeAll, beforeEach, inject } from "vitest";

export const network = setupWorker();

const baseline: (RequestHandler | WebSocketHandler)[] = [];

// WARNING: msw's resetHandlers() with no arguments restores the handlers the last resetHandlers(...handlers) call installed, so a test's per-test reset keeps only what was seeded; a seeded set is replaced, not added to, by another resetHandlers(...handlers) call, so every seed goes through this list.
export function seedHandlers(
  ...handlers: (RequestHandler | WebSocketHandler)[]
) {
  baseline.push(...handlers);

  network.resetHandlers(...baseline);
}

const unexpectedRequests: string[] = [];

const inflight = new Set<Promise<Response>>();

const abortedThisTest = new Set<string>();

const abandoned = new Set<string>();

function requestKey(input: RequestInfo | URL, init?: RequestInit) {
  const method = (
    init?.method ?? (input instanceof Request ? input.method : "GET")
  ).toUpperCase();

  const url = new URL(
    input instanceof Request ? input.url : String(input),
    location.href,
  ).href;

  return `${method} ${url}`;
}

function aborted(input: RequestInfo | URL, init?: RequestInit) {
  return (
    init?.signal?.aborted === true ||
    (input instanceof Request && input.signal.aborted)
  );
}

const originalFetch = globalThis.fetch;

async function forget(
  response: Promise<Response>,
  key: string,
  abortedOnFailure: () => boolean,
) {
  const [settled] = await Promise.allSettled([response]);

  if (settled.status === "rejected" && abortedOnFailure()) {
    abortedThisTest.add(key);
  }

  inflight.delete(response);
}

// WARNING: the service worker relays a request to this page a few milliseconds after fetch() is called, so a request the previous test fired and forgot reaches the handler lookup after resetHandlers() and is reported as the next test's unexpected request; every fetch the page started is awaited before the reset (held responses are released in onTestFinished, which runs before the next beforeEach). An aborted fetch settles at once while its relay is still on the way, so the next test ignores an unhandled relay of a request the previous test aborted, unless it fetched that request itself.
// oxlint-disable-next-line landmines/no-test-doubles -- Observation only: every call is delegated to the real fetch and only its returned promise is recorded so the reset can wait for it.
globalThis.fetch = Object.assign(
  async (input: RequestInfo | URL, init?: RequestInit) => {
    const key = requestKey(input, init);

    abandoned.delete(key);

    const response = originalFetch(input, init);

    inflight.add(response);

    void forget(response, key, () => aborted(input, init));

    return response;
  },
  originalFetch,
);

async function settleInflightFetches() {
  if (inflight.size === 0) {
    return;
  }

  await Promise.allSettled(inflight);

  await settleInflightFetches();
}

export const requests: ReturnType<Request["clone"]>[] = [];

const arrivals = new Set<{
  count: number;
  resolve: (value: undefined) => void;
}>();

export async function requested(count: number) {
  if (requests.length >= count) {
    return;
  }

  const arrival = Promise.withResolvers<undefined>();

  arrivals.add({ count, resolve: arrival.resolve });

  await arrival.promise;
}

beforeAll(async () => {
  const pendingRequests = new Map<string, ReturnType<Request["clone"]>>();

  network.events.on("request:start", ({ request, requestId }) => {
    pendingRequests.set(requestId, request.clone());
  });

  network.events.on("request:match", ({ requestId }) => {
    const request = pendingRequests.get(requestId);

    if (!request) {
      throw new Error("Missing captured network request");
    }

    requests.push(request);

    for (const arrival of arrivals) {
      if (requests.length >= arrival.count) {
        arrivals.delete(arrival);

        arrival.resolve(undefined);
      }
    }
  });

  network.events.on("request:end", ({ requestId }) => {
    pendingRequests.delete(requestId);
  });

  await network.start({
    quiet: true,
    onUnhandledFrame({ frame }) {
      checkUnhandledBrowserFrame(
        frame,
        location,
        unexpectedRequests,
        abandoned,
        inject("networkAllowOrigins") ?? [],
      );
    },
    serviceWorker: { url: "/mockServiceWorker.js" },
  });
});

beforeEach(async ({ onTestFinished }) => {
  await settleInflightFetches();

  requests.length = 0;

  arrivals.clear();

  unexpectedRequests.length = 0;

  abandoned.clear();

  for (const key of abortedThisTest) {
    abandoned.add(key);
  }

  abortedThisTest.clear();

  network.resetHandlers(...baseline);

  onTestFinished(() => {
    if (unexpectedRequests.length > 0) {
      throw new Error(
        `Unexpected network requests: ${unexpectedRequests.join(", ")}`,
      );
    }
  });
});

afterAll(async () => {
  await settleInflightFetches();

  await network.stop();
});
