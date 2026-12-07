import { HttpResponse, http } from "msw";
import { expect, test } from "vitest";

import { worker } from "../../../../../test/msw.js";
import { settledRequestSpans } from "../../../../../test/request-spans.test-utils.js";
import { ALLOWED, propagationHarness } from "../propagation.test-utils.js";

const harness = propagationHarness();

const BACKEND = "https://backend.cors.test";

const THIRD_PARTY = "https://third-party.cors.test";

const REASON = "interfere.request.propagation";

const TRACE_ID = "interfere.request.trace_id";

function answer(origin: string, reject: (method: string) => boolean) {
  const seen: { method: string; traceparent: string | null }[] = [];

  worker.use(
    http.all(`${origin}/*`, ({ request }) => {
      seen.push({
        method: request.method,
        traceparent: request.headers.get("traceparent"),
      });

      return reject(request.method)
        ? HttpResponse.error()
        : new HttpResponse(null, { status: 204 });
    }),
  );

  return seen;
}

async function spanAttributes(count: number) {
  const spans = await settledRequestSpans(harness.exporter(), count);

  return spans.map((span) => [
    span.attributes[REASON],
    span.attributes[TRACE_ID] !== undefined,
  ]);
}

test("a request that leaves with trace context records its trace id and no withheld reason", async () => {
  harness.install();

  answer(ALLOWED, () => false);

  await fetch(`${ALLOWED}/orders`);

  await expect(spanAttributes(1)).resolves.toStrictEqual([[undefined, true]]);
});

test("headers: false records every tracked request as disabled, page origin and propagateTo alike", async () => {
  harness.install({ headers: false });

  answer(ALLOWED, () => false);

  answer(globalThis.location.origin, () => false);

  await fetch(`${ALLOWED}/orders`);

  await fetch(`${globalThis.location.origin}/orders`);

  await expect(spanAttributes(2)).resolves.toStrictEqual([
    ["disabled", false],
    ["disabled", false],
  ]);
});

test("a backend host whose CORS rejects the trace headers records its requests as cors_denied once the probe failed, and unproven before", async () => {
  harness.install({ backendHosts: ["backend.cors.test"] });

  const seen = answer(BACKEND, (method) => method === "HEAD");

  await fetch(`${BACKEND}/care/rpc`, { body: "{}", method: "POST" });

  await expect
    .poll(() => seen.filter(({ method }) => method === "HEAD").length)
    .toBe(2);

  await expect
    .poll(
      () =>
        JSON.parse(
          sessionStorage.getItem("interfere:propagation_denied") ?? "[]",
        ) as unknown,
    )
    .toStrictEqual([BACKEND]);

  await fetch(`${BACKEND}/care/rpc`, { body: "{}", method: "POST" });

  await expect(spanAttributes(2)).resolves.toStrictEqual([
    ["unproven", false],
    ["cors_denied", false],
  ]);

  expect(
    seen
      .filter(({ method }) => method === "POST")
      .map(({ traceparent }) => traceparent),
  ).toStrictEqual([null, null]);
});

test("a backend host whose probe passed carries trace context and records no withheld reason", async () => {
  harness.install({ backendHosts: ["backend.cors.test"] });

  answer(BACKEND, () => false);

  await fetch(`${BACKEND}/care/rpc`, { body: "{}", method: "POST" });

  await expect
    .poll(
      () =>
        JSON.parse(
          sessionStorage.getItem("interfere:propagation_proven") ?? "{}",
        ) as unknown,
    )
    .toHaveProperty([BACKEND]);

  await fetch(`${BACKEND}/care/rpc`, { body: "{}", method: "POST" });

  await expect(spanAttributes(2)).resolves.toStrictEqual([
    ["unproven", false],
    [undefined, true],
  ]);
});

test("a request to an origin Interfere does not propagate to records no withheld reason", async () => {
  harness.install();

  answer(THIRD_PARTY, () => false);

  await fetch(`${THIRD_PARTY}/collect`);

  await expect(spanAttributes(1)).resolves.toStrictEqual([[undefined, false]]);
});

test("an XHR to a CORS-denied backend host records cors_denied like fetch", async () => {
  harness.install({ backendHosts: ["backend.cors.test"] });

  answer(BACKEND, (method) => method === "HEAD");

  await fetch(`${BACKEND}/care/rpc`, { body: "{}", method: "POST" });

  await expect
    .poll(
      () =>
        JSON.parse(
          sessionStorage.getItem("interfere:propagation_denied") ?? "[]",
        ) as unknown,
    )
    .toStrictEqual([BACKEND]);

  await new Promise<void>((resolve) => {
    const xhr = new XMLHttpRequest();

    xhr.addEventListener("loadend", () => {
      resolve();
    });

    xhr.open("POST", `${BACKEND}/care/rpc`);

    xhr.send("{}");
  });

  await expect(
    spanAttributes(2).then((rows) => rows.at(1)),
  ).resolves.toStrictEqual(["cors_denied", false]);
});

test("a request whose traceparent another tool owns records deferred when that tool had not written it", async () => {
  harness.install({ defersTraceContext: () => true });

  answer(ALLOWED, () => false);

  await fetch(`${ALLOWED}/orders`);

  await expect(spanAttributes(1)).resolves.toStrictEqual([["deferred", false]]);
});
