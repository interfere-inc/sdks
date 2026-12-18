import { once } from "node:events";
import { createServer } from "node:net";
import type { Socket } from "node:net";
import { afterEach, expect, test } from "vitest";
import * as z from "zod";

import { keepSharedTestcontainersSession } from "./testcontainers-session.ts";

const cleanups: (() => Promise<void>)[] = [];

afterEach(async () => {
  await Promise.all(cleanups.splice(0).map(async (cleanup) => cleanup()));
});

async function ryuk(reply: (socket: Socket, filter: string) => void) {
  const sockets = new Set<Socket>();
  const filters: string[] = [];

  const server = createServer((socket) => {
    sockets.add(socket);

    socket.on("error", () => undefined);

    socket.on("close", () => sockets.delete(socket));

    socket.setEncoding("utf8");

    let input = "";

    socket.on("data", (chunk) => {
      input += chunk.toString();

      if (input.endsWith("\n")) {
        filters.push(input.trim());

        reply(socket, input.trim());
      }
    });
  });

  server.listen(0, "127.0.0.1");

  await once(server, "listening");

  const address = z.object({ port: z.number() }).parse(server.address());

  cleanups.push(async () => {
    const closed = once(server, "close");

    for (const socket of sockets) {
      socket.destroy();
    }

    server.close();

    await closed;
  });

  return {
    endpoint: {
      host: "127.0.0.1",
      port: address.port,
      reaperSessionId: "run-session",
    },
    sockets,
    filters,
  };
}

test("holds an acknowledged session until the run releases it", async () => {
  const fixture = await ryuk((socket) => {
    socket.write("A");

    socket.write("CK\n");
  });

  const session = await keepSharedTestcontainersSession(fixture.endpoint);

  expect(session.stop).toBeTypeOf("function");

  expect(fixture.filters).toStrictEqual([
    "label=org.testcontainers.session-id=run-session",
  ]);

  expect(fixture.sockets.size).toBe(1);

  const [socket] = fixture.sockets;

  if (socket === undefined) {
    throw new Error("Ryuk session is not connected");
  }

  expect(socket.destroyed).toBe(false);

  const closed = once(socket, "close");

  await session.stop();

  await closed;

  expect(fixture.sockets.size).toBe(0);

  await session.stop();
});

test("refuses a reaping session that accepts TCP but closes without ACK", async () => {
  const fixture = await ryuk((socket) => socket.end());

  await expect(
    keepSharedTestcontainersSession(fixture.endpoint),
  ).rejects.toThrow(/Ryuk.*closed.*acknowledg/iu);
});

test("refuses a session that does not acknowledge the cleanup filter", async () => {
  const fixture = await ryuk((socket) => socket.end("NO\n"));

  await expect(
    keepSharedTestcontainersSession(fixture.endpoint),
  ).rejects.toThrow(/Ryuk.*acknowledg/iu);
});

test("does not admit the run until Ryuk acknowledges its cleanup filter", async () => {
  const received = Promise.withResolvers<Socket>();

  const fixture = await ryuk((socket) => received.resolve(socket));

  let admitted = false;

  const pending = (async () => {
    const session = await keepSharedTestcontainersSession(fixture.endpoint);

    admitted = true;

    return session;
  })();

  const socket = await received.promise;

  expect(admitted).toBe(false);

  socket.write("ACK\n");

  const session = await pending;

  expect(admitted).toBe(true);

  await session.stop();
});
