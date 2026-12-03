import type { Context } from "@opentelemetry/api";

let current: Context | undefined;

export function apiScope() {
  return current;
}

export function withApiScope<T>(scope: Context, fn: () => T) {
  const previous = current;

  current = scope;

  try {
    return fn();
  } finally {
    current = previous;
  }
}
