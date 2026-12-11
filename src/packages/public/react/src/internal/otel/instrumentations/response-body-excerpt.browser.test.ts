import { failedSpan, response } from "./failed-response.fixture.js";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import { HttpResponse, http } from "msw";
import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { afterEach, beforeEach, expect, test } from "vitest";
import { worker } from "../../../../test/msw.js";
import { requestSpans } from "../../../../test/request-spans.test-utils.js";
import { registerBundledInstrumentations } from "./instrumentations.js";
import type { BundledInstrumentations } from "./instrumentations.js";
import type { CaptureFailedRequestsOption } from "./failure-policy.js";

let exporter: InMemorySpanExporter;
let provider: TracerProvider;
let handle: BundledInstrumentations;
const base = `${globalThis.location.origin}/response-body-excerpt`;

function install(captureFailedRequests?: CaptureFailedRequestsOption) {
  handle = registerBundledInstrumentations(
    omitUndefined({
      ignoreUrls: [],
      tracerProvider: provider,
      captureFailedRequests,
    }),
  );
}

beforeEach(() => {
  exporter = new InMemorySpanExporter();

  provider = new TracerProvider({
    spanProcessors: [new SimpleSpanProcessor({ exporter })],
  });

  install();
});

afterEach(async () => {
  handle.dispose();

  await provider.shutdown();
});

test("records an oRPC json-wrapped failure body without knowing its shape", async () => {
  expect.hasAssertions();

  const body = JSON.stringify({
    json: {
      defined: true,
      code: "BAD_REQUEST",
      status: 400,
      message: "Phone line order cannot be retried",
    },
  });

  worker.use(
    http.post(`${base}/admin/rpc/phoneLineOrders.retry`, () =>
      response(body, {}, 400),
    ),
  );

  const result = await fetch(`${base}/admin/rpc/phoneLineOrders.retry`, {
    method: "POST",
  });

  await expect(result.text()).resolves.toBe(body);

  const span = await failedSpan(exporter);

  expect(span.attributes["http.response.body_excerpt"]).toBe(body);

  expect(
    span.events.find((item) => item.name === "exception")?.attributes?.[
      "http.response.body_excerpt"
    ],
  ).toBe(body);
});

test("records GraphQL errors and the error detail", async () => {
  expect.hasAssertions();

  worker.use(
    http.post(`${base}/graphql`, () =>
      response(
        JSON.stringify({
          data: null,
          errors: [
            { message: "Cannot query field", extensions: { code: "X" } },
          ],
        }),
        {},
        500,
      ),
    ),
  );

  await fetch(`${base}/graphql`, { method: "POST" });

  const span = await failedSpan(exporter);

  expect(span.attributes["http.response.body_excerpt"]).toContain(
    "Cannot query field",
  );

  expect(span.attributes["http.response.error_codes"]).toStrictEqual(["X"]);
});

test("records a plain-text failure body with no content-length", async () => {
  expect.hasAssertions();

  worker.use(
    http.get(
      `${base}/text`,
      () =>
        new HttpResponse("Upstream unavailable for jane@example.com", {
          status: 503,
          headers: { "content-type": "text/plain" },
        }),
    ),
  );

  await fetch(`${base}/text`);

  const span = await failedSpan(exporter);

  expect(span.attributes["http.response.body_excerpt"]).toBe(
    "Upstream unavailable for [REDACTED:email]",
  );
});

test("scrubs nested sensitive keys, secrets and personal data before export", async () => {
  expect.hasAssertions();

  worker.use(
    http.get(`${base}/sensitive`, () =>
      response(
        JSON.stringify({
          message: "Charge failed",
          customer: {
            email: "a@b.co",
            card: { number: "4242 4242 4242 4242" },
          },
          headers: { authorization: "Bearer topsecret" },
          note: "call +14155550123",
          jwt: `eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJwbGFudGVkLXVzZXIifQ.${"s".repeat(43)}`,
        }),
        {},
        402,
      ),
    ),
  );

  await fetch(`${base}/sensitive`);

  const span = await failedSpan(exporter);

  const serialized =
    JSON.stringify(span.events) + JSON.stringify(span.attributes);

  expect(serialized).not.toMatch(
    /a@b\.co|4242 4242|topsecret|4155550123|eyJhbGci/u,
  );

  expect(serialized).toContain("Charge failed");
  expect(serialized).toContain("[REDACTED:");
});

test("responseBodies false keeps codes but drops the excerpt", async () => {
  expect.hasAssertions();

  handle.dispose();

  install({ responseBodies: false });

  worker.use(
    http.get(`${base}/off`, () =>
      response(
        JSON.stringify({ code: "OFF_CODE", message: "private" }),
        {},
        400,
      ),
    ),
  );

  await fetch(`${base}/off`);

  const span = await failedSpan(exporter);

  expect(span.attributes["http.response.error_codes"]).toStrictEqual([
    "OFF_CODE",
  ]);

  expect(span.attributes["http.response.body_excerpt"]).toBeUndefined();
  expect(JSON.stringify(span.events)).not.toContain("private");
});

test("never records a successful response body", async () => {
  expect.hasAssertions();

  worker.use(
    http.get(`${base}/ok`, () =>
      response(JSON.stringify({ message: "fine", data: [1] }), {}, 200),
    ),
  );

  await fetch(`${base}/ok`);

  await expect.poll(() => requestSpans(exporter).length).toBeGreaterThan(0);

  expect(
    requestSpans(exporter).some(
      (span) =>
        span.attributes["http.response.body_excerpt"] !== undefined ||
        span.events.some(
          (event) =>
            event.attributes?.["http.response.body_excerpt"] !== undefined,
        ),
    ),
  ).toBe(false);
});

test("responseBodies false keeps an application error to its codes", async () => {
  expect.hasAssertions();

  handle.dispose();

  install({ applicationErrors: true, responseBodies: false });

  worker.use(
    http.get(`${base}/flagged`, () =>
      response(
        JSON.stringify({ error: { code: "DENIED", message: "private" } }),
        {},
        200,
      ),
    ),
  );

  await fetch(`${base}/flagged`);

  const span = await failedSpan(exporter);

  expect(span.attributes["http.response.error_codes"]).toStrictEqual([
    "DENIED",
  ]);

  expect(JSON.stringify(span.events)).not.toContain("private");
});

test("a flagged HTTP-200 application error records its body excerpt", async () => {
  expect.hasAssertions();

  handle.dispose();

  install({ applicationErrors: true });

  const body = JSON.stringify({ error: { code: "DENIED", message: "nope" } });

  worker.use(http.get(`${base}/flagged-on`, () => response(body, {}, 200)));

  await fetch(`${base}/flagged-on`);

  const span = await failedSpan(exporter);

  expect(span.attributes["http.response.body_excerpt"]).toBe(body);
});

test("bounds an XHR json response that has no content-length", async () => {
  expect.hasAssertions();

  const encoder = new TextEncoder();

  const body = JSON.stringify({ code: "HUGE", padding: "x".repeat(70_000) });

  worker.use(
    http.get(
      `${base}/xhr-huge`,
      () =>
        new HttpResponse(
          new ReadableStream({
            start(controller) {
              controller.enqueue(encoder.encode(body));

              controller.close();
            },
          }),
          { status: 422, headers: { "content-type": "application/json" } },
        ),
    ),
  );

  const xhr = new XMLHttpRequest();

  await new Promise<void>((resolve, reject) => {
    xhr.open("GET", `${base}/xhr-huge`);

    xhr.responseType = "json";

    xhr.addEventListener("load", () => resolve());

    xhr.addEventListener("error", () => reject(new Error("XHR failed")));

    xhr.send();
  });

  const span = await failedSpan(exporter);

  expect(span.attributes["interfere.http.capture_skip_reason"]).toBe(
    "over-64KiB",
  );

  expect(span.attributes["http.response.body_excerpt"]).toBeUndefined();
});
