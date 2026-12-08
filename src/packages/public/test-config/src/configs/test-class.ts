const testFile = /\.test\.[cm]?tsx?$/u;

const infrastructureClasses = new Set([
  "integration",
  "worker",
  "browser",
  "chromium",
  "native",
  "r2-native",
  "permissions-native",
  "sql",
  "workload",
]);

type TestClass =
  | "unit"
  | "integration"
  | "worker"
  | "browser"
  | "chromium"
  | "native"
  | "r2-native"
  | "permissions-native"
  | "sql"
  | "workload";

export type ProjectClass = "unit" | "integration" | "worker" | "browser";

declare module "vitest" {
  interface ProvidedContext {
    testClass: ProjectClass;
    testResources: readonly string[];
    testVariantOf: string;
  }
}

function isTestClass(token: string): token is Exclude<TestClass, "unit"> {
  return infrastructureClasses.has(token);
}

/**
 * The class a test file declares by the suffix before `.test.`: `unit` for a
 * plain `*.test.ts`, which runs in process only, or the infrastructure class
 * (`integration`, `worker`, `browser`, ...) whose project owns real processes,
 * sockets and containers. Returns `undefined` for a file that is not a test.
 */
export function testClassOf(file: string) {
  if (!testFile.test(file)) {
    return;
  }

  const name = file.slice(file.lastIndexOf("/") + 1).replace(testFile, "");

  const token = name.slice(name.lastIndexOf(".") + 1);

  return name.includes(".") && isTestClass(token) ? token : "unit";
}
