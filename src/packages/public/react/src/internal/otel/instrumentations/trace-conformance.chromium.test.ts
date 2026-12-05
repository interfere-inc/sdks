import { ROOT_CONTEXT, defaultTextMapGetter, trace } from "@opentelemetry/api";
import { W3CTraceContextPropagator } from "@opentelemetry/core";
import { nativeBrowserFixture } from "@interfere/test-config/native-browser";
import { HttpResponse, http } from "msw";
import { beforeEach, expect, test } from "vitest";

interface Received {
  method: string;
  path: string;
  headers: Record<string, string>;
}

let received: Received[];

const createPage = nativeBrowserFixture(
  new URL("../../../../test/trace-conformance.fixture.ts", import.meta.url),
  [
    http.all("*", ({ request }) => {
      received.push({
        method: request.method,
        path: new URL(request.url).pathname,
        headers: Object.fromEntries(request.headers),
      });

      const headers = new Headers({
        "access-control-allow-origin": request.headers.get("origin") ?? "*",
        "access-control-allow-credentials": "true",
        "access-control-allow-methods": "GET",
        "access-control-allow-headers":
          "authorization, traceparent, tracestate, baggage",
      });

      if (request.method === "OPTIONS") {
        return new HttpResponse(null, { status: 204, headers });
      }

      return HttpResponse.json({ ok: true }, { headers });
    }),
  ],
);

beforeEach(() => {
  received = [];
});

function serverContinues(headers: Record<string, string>) {
  return trace.getSpanContext(
    new W3CTraceContextPropagator().extract(
      ROOT_CONTEXT,
      headers,
      defaultTextMapGetter,
    ),
  );
}

test.each(["fetch", "xhr"] as const)(
  "a cross-origin %s behind a CORS preflight reaches a Node OpenTelemetry server as the child of its browser client span",
  async (transport) => {
    const runtime = await createPage();

    const backend = await createPage();

    const target = new URL("/me", backend.page.url()).href;

    await runtime.page.evaluate(
      async (origin) => globalThis.traceConformanceFixture.install([origin]),
      new URL(target).origin,
    );

    const status = await runtime.page.evaluate(
      async ({ url, kind }) =>
        kind === "fetch"
          ? globalThis.traceConformanceFixture.fetch(url)
          : globalThis.traceConformanceFixture.xhr(url),
      { url: target, kind: transport },
    );

    expect(status).toBe(200);

    expect(
      received.map(({ method, path }) => `${method} ${path}`),
    ).toStrictEqual(["OPTIONS /me", "GET /me"]);

    const request = received.find(({ method }) => method === "GET");

    const clientSpans = async () =>
      runtime.page.evaluate(() =>
        globalThis.traceConformanceFixture.clientSpans(),
      );

    await expect.poll(clientSpans).toHaveLength(1);

    const [client] = await clientSpans();

    expect(client?.url).toBe(target);
    expect(client?.requestTraceId).toBe(client?.traceId);

    expect(serverContinues(request?.headers ?? {})).toStrictEqual({
      traceId: client?.traceId,
      spanId: client?.spanId,
      traceFlags: 1,
      isRemote: true,
    });

    expect(request?.headers["baggage"]).toBe(
      "interfere.session.id=conformance-session",
    );
  },
);
