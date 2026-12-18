import net from "node:net";
import { afterAll, afterEach } from "vitest";
import * as z from "zod";
import {
  isOutboundAllowed,
  networkAllowEnv,
  parseNetworkAllowlist,
} from "./network-allowlist.ts";

const port = z.union([z.number(), z.string().regex(/^\d+$/u)]);

const connectOptions = z.object({
  host: z.string().optional(),
  port,
  path: z.undefined().optional(),
  lookup: z
    .custom<net.LookupFunction>(
      (value) => z.instanceof(Function).safeParse(value).success,
    )
    .optional(),
});

const positional = z.tuple([port, z.string().optional()]).rest(z.unknown());

const normalizedArguments = z.tuple([z.array(z.unknown())]).rest(z.unknown());

const resolved = z.union([
  z.string(),
  z.array(z.object({ address: z.string() })),
]);

type LooseConnect = (this: net.Socket, ...args: unknown[]) => net.Socket;

const violations: string[] = [];

function destinationOf(candidate: unknown[]) {
  const [first] = candidate;

  const options = connectOptions.safeParse(first);

  if (options.success) {
    return {
      host: options.data.host ?? "localhost",
      port: options.data.port,
      lookup: options.data.lookup,
      raw: first instanceof Object ? first : undefined,
    };
  }

  const direct = positional.safeParse(candidate);

  return direct.success
    ? {
        host: direct.data[1] ?? "localhost",
        port: direct.data[0],
        lookup: undefined,
        raw: undefined,
      }
    : undefined;
}

function blocked(target: string) {
  const origin = (new Error("origin").stack ?? "")
    .split("\n")
    .filter((line) => !line.includes("node-network-guard"))
    .slice(1, 7)
    .join("\n");

  violations.push(`Blocked outbound connection to ${target}\n${origin}`);

  return Object.assign(
    new Error(
      `Blocked outbound connection to ${target}: tests may reach only loopback emulators and hosts listed in ${networkAllowEnv}; mock it with msw`,
    ),
    { code: "ERR_TEST_NETWORK_BLOCKED" },
  );
}

// oxlint-disable-next-line typescript/unbound-method, typescript/no-unsafe-type-assertion -- The original is called through apply(this, ...) below, so it is never detached from its socket, and its overloads are narrowed to the loose signature the guard forwards.
const original = net.Socket.prototype.connect as LooseConnect;

net.Socket.prototype.connect = function guardedConnect(
  this: net.Socket,
  ...args: unknown[]
) {
  const normalized = normalizedArguments.safeParse(args);

  const destination = destinationOf(
    normalized.success ? normalized.data[0] : args,
  );

  const allowlist = parseNetworkAllowlist(process.env[networkAllowEnv]);

  if (
    destination === undefined ||
    isOutboundAllowed(destination.host, destination.port, allowlist)
  ) {
    return original.apply(this, args);
  }

  const target = `${destination.host}:${destination.port}`;

  if (destination.lookup === undefined || destination.raw === undefined) {
    const error = blocked(target);

    process.nextTick(() => this.destroy(error));

    return this;
  }

  const { lookup } = destination;

  // WARNING: msw's socket interceptor connects an answered request to its real hostname through a mock lookup that resolves to loopback, so a custom lookup is judged by the address it returns, not by the name.
  const guardedLookup: net.LookupFunction = (
    hostname,
    dnsOptions,
    callback,
  ) => {
    lookup(hostname, dnsOptions, (error, address, family) => {
      const addresses = error
        ? []
        : [resolved.parse(address)]
            .flat()
            .map((entry) => (entry instanceof Object ? entry.address : entry));

      if (
        addresses.some(
          (entry) => !isOutboundAllowed(entry, destination.port, allowlist),
        )
      ) {
        callback(blocked(target), "", 4);

        return;
      }

      callback(error, address, family);
    });
  };

  Object.assign(destination.raw, { lookup: guardedLookup });

  return original.apply(this, args);
} as net.Socket["connect"];

export function drainNetworkViolations() {
  return violations.splice(0);
}

export function assertNoNetworkViolations() {
  const found = drainNetworkViolations();

  if (found.length > 0) {
    throw new Error(`Unmocked outbound network access:\n${found.join("\n")}`);
  }
}

afterEach(assertNoNetworkViolations);

afterAll(() => {
  net.Socket.prototype.connect = original as net.Socket["connect"];

  assertNoNetworkViolations();
});
