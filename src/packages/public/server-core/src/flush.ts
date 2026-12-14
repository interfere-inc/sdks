import type { TracerProvider as ApiTracerProvider } from "@opentelemetry/api";
import type { TracerProvider } from "@opentelemetry/sdk-trace";

export function canFlush(
  provider: ApiTracerProvider,
): provider is ApiTracerProvider & Pick<TracerProvider, "forceFlush"> {
  return "forceFlush" in provider && typeof provider.forceFlush === "function";
}

export async function withinFlushBudget(
  budgetMs: number,
  flushes: Promise<unknown>,
) {
  let timer: ReturnType<typeof setTimeout> | undefined;

  const budget = new Promise<void>((resolve) => {
    timer = setTimeout(resolve, budgetMs);
  });

  try {
    await Promise.race([flushes, budget]);
  } finally {
    clearTimeout(timer);
  }
}
