import { promisify } from "node:util";

export type Spawner = (...args: never[]) => object | string;

function isSpawner(value: unknown): value is Spawner {
  return typeof value === "function";
}

/**
 * Wraps a child_process spawner so `check` runs before every call, through the
 * function itself and through its `util.promisify.custom` form.
 */
export function guardSpawner(
  original: Spawner,
  check: (args: readonly unknown[]) => void,
) {
  // WARNING: node defines exec[promisify.custom] and execFile[promisify.custom] read-only and non-configurable, so a Proxy over the real function may not return a guarded custom form; the target is a fresh bound copy that owns a configurable one instead.
  const target = original.bind(undefined);

  const guarded = new Proxy(target, {
    get(self, property) {
      // oxlint-disable-next-line anti-slop/no-reflect-get -- The guard reads its own promisify.custom from the target and forwards every other key to the real function.
      const value: unknown = Reflect.get(
        property === promisify.custom ? self : original,
        property,
      );

      return value;
    },
    apply(_self, _thisArgument, args: never[]) {
      check(args);

      return original(...args);
    },
  });

  const custom: unknown = Object.getOwnPropertyDescriptor(
    original,
    promisify.custom,
  )?.value;

  if (isSpawner(custom)) {
    Object.defineProperty(target, promisify.custom, {
      configurable: true,
      value: custom === original ? guarded : guardSpawner(custom, check),
    });
  }

  return guarded;
}
