export const networkAllowEnv = "INTERFERE_TEST_NETWORK_ALLOW";

export interface AllowedDestination {
  host: string;
  port: string | undefined;
}

const loopbackNames = new Set([
  "localhost",
  "0.0.0.0",
  "host.docker.internal",
  "::1",
  "::",
]);

function normalizeHost(host: string) {
  return host.toLowerCase().replaceAll(/^\[|\]$/gu, "");
}

const unresolvableSuffixes = [".test", ".invalid", ".example"];

export function isUnresolvableHost(host: string) {
  const name = normalizeHost(host);

  return unresolvableSuffixes.some((suffix) => name.endsWith(suffix));
}

export function isLoopbackHost(host: string) {
  const name = normalizeHost(host);

  return (
    loopbackNames.has(name) ||
    name.endsWith(".localhost") ||
    /^127(?:\.\d{1,3}){3}$/u.test(name) ||
    /^::ffff:127(?:\.\d{1,3}){3}$/u.test(name)
  );
}

export function parseNetworkAllowlist(value: string | undefined) {
  return (value ?? "")
    .split(",")
    .map((entry) => entry.trim())
    .filter((entry) => entry !== "")
    .map((entry) => {
      const { hostname, port } = new URL(`tcp://${entry}`);

      return { host: normalizeHost(hostname), port: port || undefined };
    });
}

export function isOutboundAllowed(
  host: string,
  port: number | string | undefined,
  allowlist: readonly AllowedDestination[],
) {
  if (isLoopbackHost(host) || isUnresolvableHost(host)) {
    return true;
  }

  const name = normalizeHost(host);

  return allowlist.some(
    (entry) =>
      entry.host === name &&
      (entry.port === undefined || entry.port === String(port)),
  );
}
