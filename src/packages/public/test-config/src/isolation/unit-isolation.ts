import { syncBuiltinESMExports } from "node:module";
import net from "node:net";
import { constants } from "node:os";
import process from "node:process";
import { afterAll, afterEach } from "vitest";
import * as z from "zod";
import { isLoopbackHost } from "../network/network-allowlist.ts";
import { guardSpawner } from "./guarded-spawner.ts";
import type { Spawner } from "./guarded-spawner.ts";

interface Isolation {
  active: boolean;
  violations: string[];
  servers: Set<net.Server>;
}

declare global {
  var interfereUnitIsolation: Isolation | undefined;
}

// WARNING: the state lives on globalThis because a CommonJS dependency can keep a guarded spawner from an earlier test file in the same process, and it must still see whether a unit file is running now.
const state = globalThis.interfereUnitIsolation ?? {
  active: false,
  violations: [],
  servers: new Set<net.Server>(),
};

globalThis.interfereUnitIsolation = state;

const childProcess = process.getBuiltinModule("node:child_process");

const spawners = {
  spawn: childProcess.spawn,
  spawnSync: childProcess.spawnSync,
  exec: childProcess.exec,
  execSync: childProcess.execSync,
  execFile: childProcess.execFile,
  execFileSync: childProcess.execFileSync,
  fork: childProcess.fork,
};

type LooseConnect = (this: net.Socket, ...args: unknown[]) => net.Socket;

type LooseListen = (this: net.Server, ...args: unknown[]) => net.Server;

// oxlint-disable-next-line typescript/unbound-method, typescript/no-unsafe-type-assertion -- The original is called through apply(this, ...) below, so it is never detached from its socket, and its overloads are narrowed to the loose signature the guard forwards.
const originalConnect = net.Socket.prototype.connect as LooseConnect;

// oxlint-disable-next-line typescript/unbound-method, typescript/no-unsafe-type-assertion -- The original is called through apply(this, ...) below, so it is never detached from its server, and its overloads are narrowed to the loose signature the guard forwards.
const originalListen = net.Server.prototype.listen as LooseListen;

function origin() {
  return (new Error("origin").stack ?? "")
    .split("\n")
    .filter(
      (line) =>
        !line.includes("isolation/unit-isolation.ts") &&
        !line.includes("isolation/guarded-spawner.ts"),
    )
    .slice(1, 7)
    .join("\n");
}

function record(violation: string) {
  state.violations.push(`${violation}\n${origin()}`);
}

function blockedProcess(name: string, original: Spawner) {
  return guardSpawner(original, (args) => {
    if (!state.active) {
      return;
    }

    const call = `${name}(${String(args[0])})`;

    record(`Blocked ${call} in a unit test`);

    throw Object.assign(
      new Error(
        `Blocked ${call}: a *.test.ts file runs in process only; start processes, containers and runtimes in a *.integration.test.ts file`,
      ),
      { code: "ERR_TEST_PROCESS_BLOCKED" },
    );
  });
}

const refuse = () => -constants.errno.ECONNREFUSED;

const socketHandle = z.object({
  _handle: z.custom<object>((value) => value instanceof Object).nullish(),
});

function judge(socket: net.Socket, address: string, port: number | undefined) {
  const { _handle: handle } = socketHandle.parse(socket);

  // WARNING: msw answers a request by giving the socket handle its own connect, so a handle with its own connect never dials and must not be judged.
  if (
    !state.active ||
    handle === undefined ||
    handle === null ||
    Object.hasOwn(handle, "connect")
  ) {
    return;
  }

  const key = port === undefined ? `pipe:${address}` : `tcp:${port}`;

  const owned =
    (port === undefined || isLoopbackHost(address)) &&
    [...state.servers].some(
      (server) =>
        server.listening && listenAddress.parse(server.address()) === key,
    );

  if (owned) {
    return;
  }

  const target = port === undefined ? address : `${address}:${port}`;

  record(
    `Blocked connection to ${target}, which this unit test process does not listen on; move the test to a *.integration.test.ts file`,
  );

  Object.assign(handle, { connect: refuse, connect6: refuse });
}

const watched = new WeakSet<net.Socket>();

function isolatedConnect(this: net.Socket, ...args: unknown[]) {
  if (!watched.has(this)) {
    watched.add(this);

    this.on("connectionAttempt", (address: string, port?: number) => {
      judge(this, address, port);
    });
  }

  return originalConnect.apply(this, args);
}

const listenAddress = z.union([
  z.string().transform((path) => `pipe:${path}`),
  z.object({ port: z.number() }).transform(({ port }) => `tcp:${port}`),
  z.null().transform(() => undefined),
]);

function trackedListen(this: net.Server, ...args: unknown[]) {
  state.servers.add(this);

  return originalListen.apply(this, args);
}

function install() {
  Object.assign(childProcess, {
    spawn: blockedProcess("spawn", spawners.spawn),
    spawnSync: blockedProcess("spawnSync", spawners.spawnSync),
    exec: blockedProcess("exec", spawners.exec),
    execSync: blockedProcess("execSync", spawners.execSync),
    execFile: blockedProcess("execFile", spawners.execFile),
    execFileSync: blockedProcess("execFileSync", spawners.execFileSync),
    fork: blockedProcess("fork", spawners.fork),
  });

  Object.assign(net.Socket.prototype, { connect: isolatedConnect });

  Object.assign(net.Server.prototype, { listen: trackedListen });

  syncBuiltinESMExports();

  state.active = true;
}

function restore() {
  state.active = false;

  for (const server of state.servers) {
    if (!server.listening) {
      state.servers.delete(server);
    }
  }

  Object.assign(childProcess, spawners);

  Object.assign(net.Socket.prototype, { connect: originalConnect });

  Object.assign(net.Server.prototype, { listen: originalListen });

  syncBuiltinESMExports();
}

/**
 * Returns and clears the processes and connections the unit isolation guard
 * blocked since the last drain.
 */
export function drainIsolationViolations() {
  return state.violations.splice(0);
}

/**
 * Fails when a unit test started a process or connected to a port or socket
 * this process does not listen on, even if the code under test swallowed the
 * error the guard raised.
 */
export function assertNoIsolationViolations() {
  const found = drainIsolationViolations();

  if (found.length > 0) {
    throw new Error(
      `A unit test reached outside its process:\n${found.join("\n")}`,
    );
  }
}

install();

afterEach(assertNoIsolationViolations);

afterAll(() => {
  restore();

  assertNoIsolationViolations();
});
