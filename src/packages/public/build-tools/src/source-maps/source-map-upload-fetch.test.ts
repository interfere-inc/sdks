import { InterfereClient, InterfereTimeoutError } from "@interfere/javascript";

import type { IncomingMessage, Server, ServerResponse } from "node:http";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, beforeEach, expect, test } from "vitest";

import { sourceMapUploadFetch } from "./source-map-upload-fetch";
import { uploadSourceMapRequest } from "./upload/request";

const ABORT_AFTER_MS = 20;

let server: Server;
let origin: string;
let onRequest: (request: IncomingMessage, response: ServerResponse) => void;

function respond(_request: IncomingMessage, response: ServerResponse) {
  response.setHeader("content-type", "application/json");

  response.end(JSON.stringify({ objectKey: "map" }));
}

function never(request: IncomingMessage) {
  request.resume();
}

beforeEach(async () => {
  onRequest = respond;

  server = createServer((request, response) => {
    onRequest(request, response);
  });

  await new Promise<void>((resolve) => {
    server.listen(0, "127.0.0.1", resolve);
  });

  origin = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
});

afterEach(async () => {
  server.closeAllConnections();

  await new Promise((resolve) => {
    server.close(resolve);
  });
});

function createClient(timeoutInSeconds: number) {
  return new InterfereClient({
    apiKey: { token: "secret" },
    baseUrl: origin,
    fetch: sourceMapUploadFetch,
    maxRetries: 0,
    timeoutInSeconds,
  });
}

async function upload(client: InterfereClient, signal: AbortSignal) {
  return client.releases.uploadSourceMap(
    new Blob(["source map"]),
    "rel_aaaaaaaaaaaaaaaa",
    { offset: 0, path: "a.map" },
    { abortSignal: signal },
  );
}

async function failure<T>(pending: Promise<T>) {
  try {
    await pending;
  } catch (error_) {
    return error_ as Error;
  }

  throw new Error("expected the request to fail");
}

test("a request that outlives the client timeout fails with an Error that names the call", async () => {
  expect.hasAssertions();

  onRequest = never;

  const error = await failure(createClient(0.05).releases.getReleasesConfig());

  expect(error).toBeInstanceOf(InterfereTimeoutError);

  expect(error.message).toContain("GET /v3/releases/config");

  expect(error.message).not.toBe('"timeout"');
});

test("an upload timeout names its method and path", async () => {
  expect.hasAssertions();

  onRequest = never;

  const error = await failure(
    upload(createClient(0.05), new AbortController().signal),
  );

  expect(error).toBeInstanceOf(InterfereTimeoutError);

  expect(error.message).toContain("PUT /v3/releases/{releaseSlug}/source-maps");
});

test("an upload that times out once is retried once", async () => {
  expect.hasAssertions();

  let requests = 0;

  onRequest = (request, response) => {
    requests += 1;

    if (requests > 1) {
      respond(request, response);
    }
  };

  const controller = new AbortController();

  await uploadSourceMapRequest(
    async () => upload(createClient(0.05), controller.signal),
    controller.signal,
  );

  expect(requests).toBe(2);
});

test("a caller cancellation still rejects with the caller's reason", async () => {
  expect.hasAssertions();

  onRequest = never;

  const controller = new AbortController();

  const pending = failure(upload(createClient(30), controller.signal));

  setTimeout(() => {
    controller.abort(new Error("session cancelled"));
  }, ABORT_AFTER_MS);

  const error = await pending;

  expect(error).not.toBeInstanceOf(InterfereTimeoutError);

  expect(error.message).toContain("aborted");
});
