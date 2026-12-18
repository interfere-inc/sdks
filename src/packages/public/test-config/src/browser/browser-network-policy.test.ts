import * as z from "zod";
import { once } from "node:events";
import { createServer } from "node:http";
import { afterAll, beforeAll, expect, test } from "vitest";
import { setupServer } from "msw/node";
import { fetchNetwork } from "../fetch-network.ts";
import { checkUnhandledBrowserFrame } from "./browser-network-policy.ts";
import { HttpResponse, http } from "msw";
import { WebSocketNetworkFrame } from "msw/experimental";

const origin = createServer((_request, response) => response.end("local"));
let page: URL;

beforeAll(async () => {
  origin.listen(0, "127.0.0.1");

  await once(origin, "listening");

  const { port } = z.object({ port: z.number() }).parse(origin.address());

  page = new URL(`http://127.0.0.1:${port}`);
});

afterAll(async () => origin[Symbol.asyncDispose]());

test("allows Vite assets, records unexpected HTTP requests, and keeps fetch handlers active", async () => {
  const unexpected: string[] = [];

  const network = fetchNetwork(
    http.get(new URL("/fixture", page).href, () => HttpResponse.text("mocked")),
  );

  network.configure({
    onUnhandledFrame: ({ frame }) =>
      checkUnhandledBrowserFrame(frame, page, unexpected),
  });

  network.enable();

  try {
    await expect((await fetch(new URL("/fixture", page))).text()).resolves.toBe(
      "mocked",
    );

    await expect(
      (await fetch(new URL("/@vite/client", page))).text(),
    ).resolves.toBe("local");

    const forbidden = new URL("/undeclared", page);

    const rejected = await fetch(forbidden);

    expect(rejected.status).toBe(500);

    await expect(rejected.json()).resolves.toMatchObject({
      message: `Unexpected request: GET ${forbidden.href}`,
    });

    expect(unexpected).toStrictEqual([`GET ${forbidden.href}`]);
  } finally {
    network.disable();
  }
});

test("allows an unhandled WebSocket on the page host or any loopback emulator, and records any other", async () => {
  expect.hasAssertions();

  const network = setupServer();
  const unexpected: string[] = [];

  const local = Promise.withResolvers<WebSocketNetworkFrame>();
  const emulator = Promise.withResolvers<WebSocketNetworkFrame>();
  const remote = Promise.withResolvers<WebSocketNetworkFrame>();

  const frames = new Map([
    [page.host, local],
    ["127.0.0.1:9", emulator],
    ["sync.example.com", remote],
  ]);

  network.listen({
    onUnhandledFrame({ frame }) {
      if (frame instanceof WebSocketNetworkFrame) {
        frames.get(frame.data.connection.client.url.host)?.resolve(frame);
      }

      throw new Error("recorded, not connected");
    },
  });

  const sockets = [
    new WebSocket(Object.assign(new URL("/socket", page), { protocol: "ws:" })),
    new WebSocket("ws://127.0.0.1:9/sync"),
    new WebSocket("wss://sync.example.com/socket"),
  ];

  try {
    const [localFrame, emulatorFrame, remoteFrame] = await Promise.all([
      local.promise,
      emulator.promise,
      remote.promise,
    ]);

    checkUnhandledBrowserFrame(localFrame, page, unexpected);

    checkUnhandledBrowserFrame(
      emulatorFrame,
      new URL("http://localhost"),
      unexpected,
    );

    expect(unexpected).toStrictEqual([]);

    expect(() =>
      checkUnhandledBrowserFrame(remoteFrame, page, unexpected),
    ).toThrow("Unexpected WebSocket: wss://sync.example.com/socket");

    expect(unexpected).toStrictEqual(["WS wss://sync.example.com/socket"]);

    expect(() =>
      checkUnhandledBrowserFrame(remoteFrame, page, [], new Set(), [
        "wss://sync.example.com",
      ]),
    ).not.toThrow();

    for (const socket of sockets) {
      socket.close();
    }
  } finally {
    network.close();
  }
});

test("rejects unsupported protocols", () => {
  expect(() =>
    checkUnhandledBrowserFrame({ protocol: "custom" }, page, []),
  ).toThrow("Unexpected network protocol: custom");
});

test.for([
  "/replay/chunks/session/w0/0",
  "/v3/workspaces/org-previous/problems/previous/timeseries",
])(
  "passes through a late relay of an aborted %s request, and still records a new request",
  async (path) => {
    const unexpected: string[] = [];
    const relayed = new URL(path, page);
    const abandoned = new Set<string>();

    const network = fetchNetwork();

    network.configure({
      onUnhandledFrame: ({ frame }) =>
        checkUnhandledBrowserFrame(frame, page, unexpected, abandoned),
    });

    network.enable();

    try {
      abandoned.add(`GET ${relayed.href}`);

      await expect((await fetch(relayed)).text()).resolves.toBe("local");

      expect(unexpected).toStrictEqual([]);

      abandoned.clear();

      expect((await fetch(relayed)).status).toBe(500);

      expect(unexpected).toStrictEqual([`GET ${relayed.href}`]);
    } finally {
      network.disable();
    }
  },
);

test("allows the page origin its own static media and image-resizing paths but not its other paths", async () => {
  expect.hasAssertions();

  const unexpected: string[] = [];

  const network = fetchNetwork();

  network.configure({
    onUnhandledFrame: ({ frame }) =>
      checkUnhandledBrowserFrame(frame, page, unexpected),
  });

  network.enable();

  try {
    const bodies = await Promise.all(
      [
        "/sfx/material-tap-01.wav",
        "/diagram.avif",
        "/cdn-cgi/image/format=auto,width=880/dashboard.png",
      ].map(async (path) => (await fetch(new URL(path, page))).text()),
    );

    expect(bodies).toStrictEqual(["local", "local", "local"]);

    expect(unexpected).toStrictEqual([]);

    expect((await fetch(new URL("/api/session", page))).status).toBe(500);

    expect(unexpected).toStrictEqual([
      `GET ${new URL("/api/session", page).href}`,
    ]);
  } finally {
    network.disable();
  }
});

test.for(["api.billing.test", "api.billing.invalid", "api.billing.example"])(
  "records an unhandled HTTP request to the reserved host %s like any other host",
  async (host) => {
    const unexpected: string[] = [];
    const reserved = new URL(`https://${host}/v1/invoices`);

    const network = fetchNetwork(
      http.get(new URL("/mocked", reserved).href, () =>
        HttpResponse.text("mocked"),
      ),
    );

    network.configure({
      onUnhandledFrame: ({ frame }) =>
        checkUnhandledBrowserFrame(frame, page, unexpected),
    });

    network.enable();

    try {
      await expect(
        (await fetch(new URL("/mocked", reserved))).text(),
      ).resolves.toBe("mocked");

      expect(unexpected).toStrictEqual([]);

      expect((await fetch(reserved)).status).toBe(500);

      expect(unexpected).toStrictEqual([`GET ${reserved.href}`]);
    } finally {
      network.disable();
    }
  },
);

test.for(["sync.billing.test", "sync.billing.invalid", "sync.billing.example"])(
  "records an unhandled WebSocket to the reserved host %s like any other host",
  async (host) => {
    expect.hasAssertions();

    const network = setupServer();
    const unexpected: string[] = [];
    const frame = Promise.withResolvers<WebSocketNetworkFrame>();

    network.listen({
      onUnhandledFrame({ frame: unhandled }) {
        if (unhandled instanceof WebSocketNetworkFrame) {
          frame.resolve(unhandled);
        }

        throw new Error("recorded, not connected");
      },
    });

    const socket = new WebSocket(`wss://${host}/socket`);

    try {
      const received = await frame.promise;

      expect(() =>
        checkUnhandledBrowserFrame(received, page, unexpected),
      ).toThrow(`Unexpected WebSocket: wss://${host}/socket`);

      expect(unexpected).toStrictEqual([`WS wss://${host}/socket`]);

      socket.close();
    } finally {
      network.close();
    }
  },
);
