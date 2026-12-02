import { HttpResponse, http } from "msw";
import { beforeEach, expect, onTestFinished, test } from "vitest";

import { setupErrorsPlugin } from "../../../../test/fixtures/errors.test-utils.js";
import { worker } from "../../../../test/msw.js";
import { registerBundledInstrumentations } from "./instrumentations.js";

let harness: ReturnType<typeof setupErrorsPlugin>;

beforeEach(() => {
  harness = setupErrorsPlugin();

  const { dispose } = registerBundledInstrumentations({
    ignoreUrls: [],
    tracerProvider: harness.handle.tracerProvider,
  });

  onTestFinished(dispose);

  worker.use(
    http.post(
      `${location.origin}/api/items`,
      () => new HttpResponse(null, { status: 200 }),
    ),
  );
});

async function send(path: string) {
  await new Promise<void>((resolve) => {
    const xhr = new XMLHttpRequest();

    xhr.addEventListener("loadend", () => {
      resolve();
    });

    xhr.open("POST", `${location.origin}${path}`);

    xhr.send("{}");
  });
}

function exceptionPaths() {
  return harness.exporter
    .getFinishedSpans()
    .filter((span) => span.events.some((event) => event.name === "exception"))
    .map((span) => new URL(String(span.attributes["url.full"])).pathname);
}

const CLOUDFLARE_PATHS = [
  "/cdn-cgi/challenge-platform/h/b/precursor/8a1f3c2d9e/1764700000/abc123",
  "/cdn-cgi/rum?ray=9a8b7c",
  "/cdn-cgi/zaraz/t",
  "/cdn-cgi/bm/cv/result",
  "/cdn-cgi/scripts/5c5dd728/cloudflare-static/email-decode.min.js",
];

test.each(CLOUDFLARE_PATHS)(
  "a failed %s request raises no exception",
  async (path) => {
    worker.use(
      http.post(
        `${location.origin}${path.split("?")[0]}`,
        () => new HttpResponse(null, { status: 403 }),
      ),
    );

    await send(path);

    await send("/api/items");

    await expect
      .poll(() => harness.exporter.getFinishedSpans().length)
      .toBeGreaterThan(0);

    expect(exceptionPaths()).not.toContain(
      new URL(path, location.origin).pathname,
    );
  },
);

test("a Cloudflare request that never reaches the network raises no exception", async () => {
  worker.use(
    http.post(
      `${location.origin}/cdn-cgi/challenge-platform/h/b/precursor/x`,
      () => HttpResponse.error(),
    ),
  );

  await send("/cdn-cgi/challenge-platform/h/b/precursor/x");

  await send("/api/items");

  await expect
    .poll(() => harness.exporter.getFinishedSpans().length)
    .toBeGreaterThan(0);

  expect(exceptionPaths()).toStrictEqual([]);
});

test.each(["/api/items", "/cdn-cgi/image/width=80/logo.png"])(
  "a failed %s request is still captured",
  async (path) => {
    worker.use(
      http.post(
        `${location.origin}${path}`,
        () => new HttpResponse(null, { status: 500 }),
      ),
    );

    await send(path);

    await expect.poll(exceptionPaths).toContain(path);
  },
);
