import { once } from "node:events";
import http_, { createServer } from "node:http";
import net from "node:net";
import { afterAll, beforeAll, expect, test } from "vitest";
import { HttpResponse, http } from "msw";
import { setupServer } from "msw/node";
import * as z from "zod";
import {
  assertNoNetworkViolations,
  drainNetworkViolations,
} from "./node-network-guard.ts";

const local = createServer((_request, response) => response.end("local"));
let origin: string;

beforeAll(async () => {
  local.listen(0, "127.0.0.1");

  await once(local, "listening");

  const { port } = z.object({ port: z.number() }).parse(local.address());

  origin = `http://127.0.0.1:${port}`;
});

afterAll(async () => local[Symbol.asyncDispose]());

test("refuses a raw socket to a public address and records it", async () => {
  const socket = net.connect({ host: "192.0.2.1", port: 9 });

  const error = await new Promise<Error>((resolve) => {
    socket.once("error", resolve);
  });

  expect(error).toMatchObject({ code: "ERR_TEST_NETWORK_BLOCKED" });

  expect(drainNetworkViolations()).toStrictEqual([
    expect.stringContaining("192.0.2.1:9"),
  ]);
});

test("refuses fetch to a public address that nothing mocked", async () => {
  await expect(fetch("http://203.0.113.7/unmocked")).rejects.toThrow(
    /fetch failed/u,
  );

  expect(drainNetworkViolations()).toStrictEqual([
    expect.stringContaining("203.0.113.7:80"),
  ]);
});

test("refuses a name nothing mocked before it is resolved", async () => {
  await expect(fetch("https://api.unmocked.example.com/v1")).rejects.toThrow(
    /fetch failed/u,
  );

  expect(drainNetworkViolations()).toStrictEqual([
    expect.stringContaining("api.unmocked.example.com:443"),
  ]);
});

test("lets loopback emulators through", async () => {
  await expect((await fetch(origin)).text()).resolves.toBe("local");

  expect(drainNetworkViolations()).toStrictEqual([]);
});

test("catches the passthrough of a server left on msw's default warn strategy", async () => {
  const server = setupServer(
    http.get("http://api.mocked.test/ok", () => HttpResponse.text("mocked")),
  );

  // oxlint-disable-next-line landmines/strict-msw -- The default warn strategy is exactly what this test pins: the guard must catch what warn lets through.
  server.listen();

  try {
    await expect(
      (await fetch("http://api.mocked.test/ok")).text(),
    ).resolves.toBe("mocked");

    await expect(fetch("http://198.51.100.9/other")).rejects.toThrow(
      /fetch failed/u,
    );

    expect(drainNetworkViolations()).toContainEqual(
      expect.stringContaining("198.51.100.9:80"),
    );
  } finally {
    server.close();
  }
});

test("fails the test that left a violation behind", async () => {
  await expect(fetch("http://192.0.2.44/left-behind")).rejects.toThrow(
    /fetch failed/u,
  );

  expect(() => assertNoNetworkViolations()).toThrow(/192\.0\.2\.44:80/u);

  expect(drainNetworkViolations()).toStrictEqual([]);
});

function lookupTo(address: string) {
  return ((_hostname, options, callback) => {
    if (options.all) {
      callback(null, [{ address, family: 4 }]);

      return;
    }

    callback(null, address, 4);
  }) satisfies net.LookupFunction;
}

async function get(options: http_.RequestOptions | string) {
  return new Promise<string>((resolve, reject) => {
    http_
      .get(options, (response) => {
        response.setEncoding("utf8");

        let text = "";

        response.on("data", (chunk: string) => {
          text += chunk;
        });

        response.on("end", () => resolve(text));
      })
      .on("error", reject);
  });
}

test("lets msw answer a socket-level request to a resolvable public hostname", async () => {
  const server = setupServer(
    http.get("http://api.stripe.com/ok", () => HttpResponse.text("answered")),
  );

  server.listen({ onUnhandledFrame: "error" });

  try {
    await expect(get("http://api.stripe.com/ok")).resolves.toBe("answered");

    expect(drainNetworkViolations()).toStrictEqual([]);
  } finally {
    server.close();
  }
});

test("judges a custom lookup by the address it returns and lets a loopback one through", async () => {
  await expect(
    get({
      host: "emulator.lookup-fixture.com",
      port: new URL(origin).port,
      lookup: lookupTo("127.0.0.1"),
    }),
  ).resolves.toBe("local");

  expect(drainNetworkViolations()).toStrictEqual([]);
});

test("judges a custom lookup by the address it returns and refuses a public one", async () => {
  const socket = net.connect({
    host: "api.lookup-fixture.com",
    port: 9,
    lookup: lookupTo("192.0.2.50"),
  });

  const error = await new Promise<Error>((resolve) => {
    socket.once("error", resolve);
  });

  expect(error).toMatchObject({ code: "ERR_TEST_NETWORK_BLOCKED" });

  expect(drainNetworkViolations()).toStrictEqual([
    expect.stringContaining("api.lookup-fixture.com:9"),
  ]);
});
