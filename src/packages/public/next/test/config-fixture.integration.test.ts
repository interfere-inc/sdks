import { expect, test } from "vitest";
import { configCases } from "./config.fixture";

test("covers both bundlers and both baked platforms in each tracing mode", () => {
  expect.hasAssertions();

  for (const mode of ["full", "drain"]) {
    const cases = configCases.filter(
      ({ serverTracing }) => serverTracing === mode,
    );

    expect(cases.map(({ bundler }) => bundler).toSorted()).toStrictEqual([
      "turbopack",
      "webpack",
    ]);

    expect(cases.map(({ platform }) => platform)).toContain(null);
    expect(cases.map(({ platform }) => platform)).toContain("vercel");
  }
});
