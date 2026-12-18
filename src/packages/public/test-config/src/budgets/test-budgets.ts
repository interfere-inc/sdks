import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import * as z from "zod";

export const budgetFile = "test-budgets.json";

const measurement = z.strictObject({
  testP99Ms: z.number().int().nonnegative(),
  hookP99Ms: z.number().int().nonnegative(),
  tests: z.number().int().nonnegative(),
  files: z.number().int().positive(),
  runs: z.number().int().positive(),
  from: z.iso.date(),
  to: z.iso.date(),
});

const budgetsSchema = z.strictObject({
  integration: measurement.optional(),
  worker: measurement.optional(),
});

export type Budgets = z.infer<typeof budgetsSchema>;

const vitestDefaults = { testTimeout: 5000, hookTimeout: 10_000 };

const twiceRoundedUp = (milliseconds: number) =>
  Math.ceil((milliseconds * 2) / 1000) * 1000;

/**
 * The timeouts a package's `integration` or `worker` project takes from the
 * `test-budgets.json` beside its config: twice the p99 measured over merge
 * queue CI logs, rounded up to a second and never below vitest's defaults.
 * Without a measurement the project keeps vitest's defaults.
 */
export function measuredTimeouts(root: string, budgetClass: keyof Budgets) {
  const path = join(root, budgetFile);

  if (!existsSync(path)) {
    return {};
  }

  const parsed = budgetsSchema.safeParse(
    JSON.parse(readFileSync(path, "utf8")),
  );

  if (!parsed.success) {
    throw new Error(
      `${path} is not a measured test budget: ${z.prettifyError(parsed.error)}`,
    );
  }

  const measured = parsed.data[budgetClass];

  return measured === undefined
    ? {}
    : {
        testTimeout: Math.max(
          vitestDefaults.testTimeout,
          twiceRoundedUp(measured.testP99Ms),
        ),
        hookTimeout: Math.max(
          vitestDefaults.hookTimeout,
          twiceRoundedUp(measured.hookP99Ms),
        ),
      };
}
