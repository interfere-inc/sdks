import { reportChromiumFailures } from "../test/chromium-diagnostics";
import { chromium } from "@playwright/test";
import type { Browser } from "@playwright/test";
import { readFile, readdir } from "node:fs/promises";
import { dirname, join } from "node:path";
import { createRequire } from "node:module";
import * as z from "zod";
import {
  afterAll,
  assert,
  beforeAll,
  describe,
  expect,
  inject,
  test,
} from "vitest";

import {
  attribute,
  exceptions,
  exportedSpans,
} from "@interfere/test-utils/vitest/otlp";

function sessionAttribute(attributes: Parameters<typeof attribute>[0]) {
  return (
    attribute(attributes, "interfere.session.id") ??
    attribute(attributes, "session.id")
  );
}

const fixtures = inject("nextConfigFixtures");

test("shares one packed SDK installation across all four distinct production builds", () => {
  expect.hasAssertions();

  expect(fixtures).toHaveLength(4);
  expect(new Set(fixtures.map(({ root }) => root)).size).toBe(4);
  expect(new Set(fixtures.map(({ root }) => dirname(root))).size).toBe(1);

  expect(
    new Set(
      fixtures.map(({ root }) =>
        createRequire(join(root, "package.json")).resolve(
          "@interfere/next/config",
        ),
      ),
    ).size,
  ).toBe(1);
});

describe.each(fixtures)(
  "packed Next SDK in a production $bundler app with $serverTracing tracing on platform $platform",
  ({ root, env, url, requestsUrl, serverTracing, platform }) => {
    let browser: Browser | undefined;

    const allRequests = async () => {
      const response = await fetch(requestsUrl);

      return z
        .array(
          z.object({
            method: z.string(),
            url: z.string(),
            body: z.string(),
            status: z.number(),
            headers: z
              .record(z.string(), z.string())
              .transform((value) => new Headers(value)),
          }),
        )
        .parse(await response.json());
    };

    const requests = async () =>
      (await allRequests()).filter(
        (request) => !request.url.startsWith("/vendor/"),
      );

    const vendorRequests = async () =>
      (await allRequests()).filter((request) =>
        request.url.startsWith("/vendor/"),
      );

    beforeAll(async () => {
      browser = await chromium.launch({ headless: true });
    });

    afterAll(async () => browser?.close());

    test("correlates browser, route and action telemetry", async () => {
      expect.hasAssertions();

      assert(browser);

      const page = await browser.newPage({
        userAgent:
          "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
      });

      reportChromiumFailures(page);

      await page.addInitScript(() => {
        Object.assign(globalThis, { __INTERFERE_FORCE_ENABLE__: true });
      });

      expect((await page.goto(url))?.status()).toBe(200);

      await expect
        .poll(async () =>
          page.getByLabel("Session", { exact: true }).textContent(),
        )
        .toMatch(/\S/u);

      const session = await page
        .getByLabel("Session", { exact: true })
        .textContent();

      expect(session).toMatch(/\S/u);

      await page.getByRole("button", { name: "Capture client error" }).click();

      await page.getByRole("button", { name: "Successful action" }).click();

      await expect
        .poll(async () => page.getByLabel("Result").textContent())
        .toBe("action-result");

      await page.getByRole("button", { name: "Failing action" }).click();

      await expect
        .poll(async () => page.getByLabel("Result").textContent())
        .toBe("action-rejected");

      await page.getByRole("button", { name: "Failing route" }).click();

      await expect
        .poll(async () => page.getByLabel("Result").textContent())
        .toBe("route-500");

      await expect
        .poll(
          async () => {
            const received = await requests();

            return [
              "next-client-error",
              "next-action-error",
              "next-route-error",
            ].map((message) => exceptions(received, message).length);
          },
          { timeout: 15_000 },
        )
        .toEqual([1, 1, 1]);

      let received = await requests();

      const captured = [
        "next-client-error",
        "next-action-error",
        "next-route-error",
      ].map((message) => exceptions(received, message)[0]);

      const [routeError] = exceptions(received, "next-route-error");

      assert(routeError);

      const routeRequests = received.filter((request) =>
        exportedSpans([request]).some(
          (item) => item.spanId === routeError.spanId,
        ),
      );

      expect(routeRequests).toHaveLength(1);

      expect(
        routeRequests[0]?.url.startsWith("/drain/v1/traces/platform"),
      ).toBe(serverTracing === "drain");

      await expect
        .poll(
          async () =>
            (await vendorRequests()).some((request) =>
              request.body.includes(routeError.spanId),
            ),
          { timeout: 15_000 },
        )
        .toBe(serverTracing === "full" && platform === "vercel");

      await expect
        .poll(
          async () =>
            exportedSpans(await requests())
              .filter(
                (item) =>
                  attribute(item.resource, "interfere.sdk.name") ===
                  "@interfere/react",
              )
              .map((item) => item.traceId),
          { timeout: 15_000 },
        )
        .toContain(routeError.traceId);

      const release = attribute(routeError.resource, "release.slug");

      expect(release).toMatch(/^rel_/u);

      for (const item of captured) {
        assert(item);

        expect(attribute(item.resource, "release.slug")).toBe(release);
        expect(sessionAttribute(item.attributes)).toBe(session);
      }

      received = await requests();

      const successfulActions = exportedSpans(received).filter(
        (item) => item.name === "serverAction acceptance-success",
      );

      expect(successfulActions).toHaveLength(1);

      const [successfulAction] = successfulActions;

      assert(successfulAction);

      expect(
        attribute(successfulAction.attributes, "interfere.session.id"),
      ).toBe(session);

      expect(successfulAction.parentSpanId).toMatch(/\S/u);

      expect(
        exportedSpans(received).some(
          (item) =>
            item.spanId === successfulAction.parentSpanId &&
            item.traceId === successfulAction.traceId &&
            sessionAttribute(item.attributes) === session,
        ),
      ).toBe(true);

      const assets = await readdir(join(root, ".next/static"), {
        recursive: true,
      });

      const scripts = await Promise.all(
        assets
          .filter((file) => file.endsWith(".js"))
          .map(async (file) =>
            readFile(join(root, ".next/static", file), "utf8"),
          ),
      );

      expect(scripts.length).toBeGreaterThan(0);
      expect(scripts.join("\n")).not.toContain(env.INTERFERE_API_KEY);

      const serverFiles = await readdir(join(root, ".next/server"), {
        recursive: true,
      });

      const serverScripts = await Promise.all(
        serverFiles
          .filter((file) => file.endsWith(".js"))
          .map(async (file) =>
            readFile(join(root, ".next/server", file), "utf8"),
          ),
      );

      expect(serverScripts.join("\n")).toMatch(
        new RegExp(
          String.raw`__INTERFERE_PLATFORM__\W{1,6}${JSON.stringify(platform)}`,
          "u",
        ),
      );

      expect(
        (await requests())
          .filter((request) => request.url.startsWith("/drain/"))
          .every((request) => !request.body.includes(env.INTERFERE_API_KEY)),
      ).toBe(true);
    });
  },
);
