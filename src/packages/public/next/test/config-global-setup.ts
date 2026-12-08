import type { TestProject } from "vitest/node";
import { prepareConfigFixtures } from "./config.fixture";

export async function setup(project: TestProject) {
  if (
    !project.vitest.state
      .getPaths()
      .some((file) => file.endsWith("/config.integration.chromium.test.ts"))
  ) {
    return;
  }

  const prepared = await prepareConfigFixtures();

  project.provide("nextConfigFixtures", prepared.fixtures);

  return prepared.close;
}
