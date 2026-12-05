import type { BrowserContext, Page } from "playwright";

function replayDrainLock(baseUrl: string) {
  return `interfere:export:v1:replay:${JSON.stringify([baseUrl, "replay-public-key"])}`;
}

export async function startupDrainSettled(page: Page, baseUrl: string) {
  await page.evaluate(
    async (name) => navigator.locks.request(name, () => undefined),
    replayDrainLock(baseUrl),
  );
}

export async function holdReplayDrainLock(
  context: BrowserContext,
  origin: string,
) {
  const holder = await context.newPage();

  await holder.goto(`${origin}/`);

  await holder.evaluate(async (name) => {
    const granted = Promise.withResolvers<undefined>();
    const held = Promise.withResolvers<undefined>();

    void navigator.locks.request(name, async () => {
      granted.resolve(undefined);

      return held.promise;
    });

    await granted.promise;
  }, replayDrainLock(origin));

  return holder;
}
