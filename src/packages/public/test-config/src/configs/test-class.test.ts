import { expect, test } from "vitest";
import { testClassOf } from "./test-class.ts";

test.each([
  ["src/one.test.ts", "unit"],
  ["src/one.test.tsx", "unit"],
  ["src/config.build.test.ts", "unit"],
  ["src/mutators/revoke.server.test.ts", "unit"],
  ["src/demo/k2-producer.node.test.ts", "unit"],
  ["src/storage/seed.integration.test.ts", "integration"],
  ["src/storage/seed.integration.test.tsx", "integration"],
  ["test/drain/lake.worker.test.ts", "worker"],
  ["src/plugins/errors.storm.browser.test.ts", "browser"],
  ["src/chart.visual.browser.test.tsx", "browser"],
  ["test/auth/login.chromium.test.ts", "chromium"],
  ["src/storage/rows.native.test.ts", "native"],
  ["src/serving/test/read.r2-native.test.ts", "r2-native"],
  ["test/roles.permissions-native.test.ts", "permissions-native"],
  ["src/queries/rank.sql.test.ts", "sql"],
  ["test/runtime/publication.workload.test.ts", "workload"],
])("classes %s as %s", (file, expected) => {
  expect(testClassOf(file)).toBe(expected);
});

test("has no class for a file that is not a test", () => {
  expect(testClassOf("src/one.test-utils.ts")).toBeUndefined();

  expect(testClassOf("test/native-desktop/menus.desktop.ts")).toBeUndefined();
});
