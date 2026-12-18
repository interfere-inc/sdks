import childProcess, { exec, execFile, execFileSync } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import nodeHttp, { createServer } from "node:http";
import net from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";
import { promisify } from "node:util";
import { afterAll, beforeAll, expect, test } from "vitest";
import { HttpResponse, http } from "msw";
import { setupServer } from "msw/node";
import * as z from "zod";
import {
  assertNoIsolationViolations,
  drainIsolationViolations,
} from "./unit-isolation.ts";

const address = z.object({ port: z.number() });

const local = createServer((_request, response) => response.end("local"));

let origin: string;

let directory: string;

beforeAll(async () => {
  local.listen(0, "127.0.0.1");

  await once(local, "listening");

  origin = `http://127.0.0.1:${address.parse(local.address()).port}`;

  directory = await mkdtemp(join(tmpdir(), "unit-isolation-"));
});

afterAll(async () => {
  await local[Symbol.asyncDispose]();

  await rm(directory, { recursive: true, force: true });
});

async function closedPort() {
  const server = net.createServer();

  server.listen(0, "127.0.0.1");

  await once(server, "listening");

  const { port } = address.parse(server.address());

  await server[Symbol.asyncDispose]();

  return port;
}

async function refusal(socket: net.Socket) {
  return new Promise<Error>((resolve, reject) => {
    socket.once("error", resolve);

    socket.once("connect", () => {
      socket.destroy();

      reject(new Error("the guard let the connection through"));
    });
  });
}

const spawners = [
  ["spawn", () => childProcess.spawn("node", ["--version"])],
  ["spawnSync", () => childProcess.spawnSync("node", ["--version"])],
  ["exec", () => childProcess.exec("node --version")],
  ["execSync", () => childProcess.execSync("node --version")],
  ["execFile", () => childProcess.execFile("node", ["--version"])],
  ["execFileSync", () => childProcess.execFileSync("node", ["--version"])],
  ["fork", () => childProcess.fork("--version")],
] as const;

const startThroughNamedImport = () => execFileSync("node", ["--version"]);

const startThroughBuiltinModule = () =>
  process
    .getBuiltinModule("node:child_process")
    .execFileSync("git", ["--version"]);

test.each(spawners)(
  "refuses %s from a unit test and records it",
  (name, start) => {
    expect(start).toThrow(
      expect.objectContaining({ code: "ERR_TEST_PROCESS_BLOCKED" }),
    );

    expect(drainIsolationViolations()).toStrictEqual([
      expect.stringContaining(`Blocked ${name}(`),
    ]);
  },
);

const promisified = [
  ["execFile", async () => promisify(execFile)("node", ["--version"])],
  ["exec", async () => promisify(exec)("node --version")],
  [
    "execFile on the CommonJS module object",
    async () => promisify(childProcess.execFile)("node", ["--version"]),
  ],
] as const;

test.each(promisified)(
  "refuses %s through util.promisify and records it",
  async (_name, start) => {
    await expect(start()).rejects.toMatchObject({
      code: "ERR_TEST_PROCESS_BLOCKED",
    });

    expect(drainIsolationViolations()).toStrictEqual([
      expect.stringContaining("Blocked exec"),
    ]);
  },
);

test.each([
  ["exec", () => childProcess.exec],
  ["execFile", () => childProcess.execFile],
] as const)(
  "reads %s's promisify.custom through the guard without breaking a Proxy invariant",
  (name, spawner) => {
    const custom: unknown = Object.getOwnPropertyDescriptor(
      spawner(),
      promisify.custom,
    )?.value;

    expect(custom).toBeTypeOf("function");

    expect(promisify(spawner())).toBe(custom);

    expect(promisify(spawner())).toBe(promisify(spawner()));

    expect(spawner().name).toBe(name);
  },
);

test("keeps the one guarded form when a spawner is promisified twice", () => {
  const promised = promisify(execFile);

  expect(
    Object.getOwnPropertyDescriptor(promised, promisify.custom)?.value,
  ).toBe(promised);
});

test("refuses a process started through the CommonJS module object of child_process", () => {
  expect(startThroughBuiltinModule).toThrow(
    expect.objectContaining({ code: "ERR_TEST_PROCESS_BLOCKED" }),
  );

  expect(drainIsolationViolations()).toStrictEqual([
    expect.stringContaining("Blocked execFileSync(git"),
  ]);
});

test("refuses a connection to a loopback port another process owns, without dialing it", async () => {
  const port = await closedPort();

  const error = await refusal(net.connect({ host: "127.0.0.1", port }));

  expect(error).toMatchObject({ code: "ECONNREFUSED" });

  expect(drainIsolationViolations()).toStrictEqual([
    expect.stringContaining(`127.0.0.1:${port}`),
  ]);
});

test("refuses fetch to a loopback port this process does not listen on", async () => {
  const port = await closedPort();

  await expect(fetch(`http://localhost:${port}/`)).rejects.toThrow(
    /fetch failed/u,
  );

  expect(drainIsolationViolations()).toContainEqual(
    expect.stringContaining(`:${port}`),
  );
});

test("refuses a unix socket this process does not listen on", async () => {
  const path = join(directory, "foreign.sock");

  const error = await refusal(net.connect({ path }));

  expect(error).toMatchObject({ code: "ECONNREFUSED" });

  expect(drainIsolationViolations()).toStrictEqual([
    expect.stringContaining(path),
  ]);
});

test("lets a unit test reach a server it listens on in this process", async () => {
  await expect((await fetch(origin)).text()).resolves.toBe("local");

  expect(drainIsolationViolations()).toStrictEqual([]);
});

test("lets a unit test reach a unix socket it listens on in this process", async () => {
  const path = join(directory, "own.sock");

  const server = net.createServer((socket) => socket.end("pipe"));

  server.listen(path);

  await once(server, "listening");

  try {
    const socket = net.connect({ path });

    socket.setEncoding("utf8");

    const [text] = z.tuple([z.string()]).parse(await once(socket, "data"));

    expect(text).toBe("pipe");

    socket.destroy();

    expect(drainIsolationViolations()).toStrictEqual([]);
  } finally {
    await server[Symbol.asyncDispose]();
  }
});

test("forgets a port once its server closes", async () => {
  const server = net.createServer();

  server.listen(0, "127.0.0.1");

  await once(server, "listening");

  const { port } = address.parse(server.address());

  await server[Symbol.asyncDispose]();

  const error = await refusal(net.connect({ host: "127.0.0.1", port }));

  expect(error).toMatchObject({ code: "ECONNREFUSED" });

  expect(drainIsolationViolations()).toStrictEqual([
    expect.stringContaining(`127.0.0.1:${port}`),
  ]);
});

async function socketGet(url: string) {
  return new Promise<string>((resolve, reject) => {
    nodeHttp
      .get(url, (response) => {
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

test("lets msw answer a request to a loopback port without a dial", async () => {
  const port = await closedPort();

  const server = setupServer(
    http.get(`http://127.0.0.1:${port}/emulator`, () =>
      HttpResponse.text("mocked"),
    ),
  );

  server.listen({ onUnhandledFrame: "error" });

  try {
    await expect(
      (await fetch(`http://127.0.0.1:${port}/emulator`)).text(),
    ).resolves.toBe("mocked");

    await expect(socketGet(`http://127.0.0.1:${port}/emulator`)).resolves.toBe(
      "mocked",
    );

    expect(drainIsolationViolations()).toStrictEqual([]);
  } finally {
    server.close();
  }
});

test("fails the test that left a violation behind", () => {
  expect(startThroughNamedImport).toThrow(
    expect.objectContaining({ code: "ERR_TEST_PROCESS_BLOCKED" }),
  );

  expect(() => assertNoIsolationViolations()).toThrow(
    /Blocked execFileSync\(node/u,
  );

  expect(drainIsolationViolations()).toStrictEqual([]);
});

test("leaves a server's listeners as it found them, even when listen fails", async () => {
  const server = createServer();

  const before = {
    listening: server.listeners("listening"),
    close: server.listeners("close"),
  };

  server.listen(0, "127.0.0.1");

  expect(server.listeners("listening")).toStrictEqual(before.listening);

  await once(server, "listening");

  const { port } = address.parse(server.address());

  const clash = createServer();

  const clashBefore = clash.listeners("listening");

  clash.listen(port, "127.0.0.1");

  await expect(once(clash, "error")).resolves.toBeDefined();

  try {
    expect(server.listeners("close")).toStrictEqual(before.close);

    expect(clash.listeners("listening")).toStrictEqual(clashBefore);
  } finally {
    await server[Symbol.asyncDispose]();
  }
});
