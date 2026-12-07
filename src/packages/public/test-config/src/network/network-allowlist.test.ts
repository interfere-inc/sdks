import { expect, test } from "vitest";
import {
  isLoopbackHost,
  isOutboundAllowed,
  parseNetworkAllowlist,
} from "./network-allowlist.ts";

test.each([
  "localhost",
  "LOCALHOST",
  "127.0.0.1",
  "127.8.9.10",
  "::1",
  "[::1]",
  "::ffff:127.0.0.1",
  "app.localhost",
  "host.docker.internal",
])("treats %s as a local emulator host", (host) => {
  expect(isLoopbackHost(host)).toBe(true);
});

test.each(["tinybird.test", "a.b.invalid", "missing.example"])(
  "treats %s as a reserved name that never resolves",
  (host) => {
    expect(isOutboundAllowed(host, 443, [])).toBe(true);
  },
);

test.each([
  "example.com",
  "192.0.2.1",
  "10.0.0.5",
  "127.0.0.1.example.com",
  "localhost.example.com",
  "not-localhost",
  "::2",
  "",
])("rejects %s", (host) => {
  expect(isLoopbackHost(host)).toBe(false);
});

test("parses comma separated hosts with optional ports", () => {
  expect(parseNetworkAllowlist(undefined)).toStrictEqual([]);

  expect(parseNetworkAllowlist("")).toStrictEqual([]);

  expect(
    parseNetworkAllowlist(
      "emulator.example.net, other.example.net:8443 ,[fd00::1]:80",
    ),
  ).toStrictEqual([
    { host: "emulator.example.net", port: undefined },
    { host: "other.example.net", port: "8443" },
    { host: "fd00::1", port: "80" },
  ]);
});

test("allows loopback with any port and listed hosts only on their port", () => {
  const allowlist = parseNetworkAllowlist(
    "emulator.example.net,other.example.net:8443",
  );

  expect(isOutboundAllowed("127.0.0.1", 5432, allowlist)).toBe(true);

  expect(isOutboundAllowed("emulator.example.net", 1234, allowlist)).toBe(true);

  expect(isOutboundAllowed("other.example.net", 8443, allowlist)).toBe(true);

  expect(isOutboundAllowed("other.example.net", 443, allowlist)).toBe(false);

  expect(isOutboundAllowed("api.stripe.com", 443, allowlist)).toBe(false);
});
