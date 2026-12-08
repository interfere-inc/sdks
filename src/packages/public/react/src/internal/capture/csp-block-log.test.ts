import { expect, test } from "vitest";

import { createCspBlockLog } from "./csp-block-log.js";

const img = { effectiveDirective: "img-src", violatedDirective: "img-src" };

test("finds a block recorded for the exact URL", () => {
  const log = createCspBlockLog();

  log.record("https://cdn.app.test/a.png", img);

  expect(log.blockFor("https://cdn.app.test/a.png")).toStrictEqual(img);
});

test("finds a block the browser reported for the URL's origin only", () => {
  const log = createCspBlockLog();

  log.record("https://cdn.app.test", img);

  expect(log.blockFor("https://cdn.app.test/deep/a.png?v=1")).toStrictEqual(
    img,
  );
});

test("ignores the fragment on either side", () => {
  const log = createCspBlockLog();

  log.record("https://cdn.app.test/a.png", img);

  expect(log.blockFor("https://cdn.app.test/a.png#frag")).toStrictEqual(img);
});

test("misses a URL that was never blocked", () => {
  const log = createCspBlockLog();

  log.record("https://cdn.app.test/a.png", img);

  expect(log.blockFor("https://cdn.app.test/b.png")).toBeNull();

  expect(log.blockFor("https://other.test/a.png")).toBeNull();
});

test("misses a keyword blocked URI such as inline", () => {
  const log = createCspBlockLog();

  log.record("inline", img);

  expect(log.blockFor("https://cdn.app.test/a.png")).toBeNull();
});

test("keeps the newest blocks when full", () => {
  const log = createCspBlockLog(2);

  log.record("https://a.test/x", img);

  log.record("https://b.test/x", img);

  log.record("https://c.test/x", img);

  expect(log.blockFor("https://a.test/x")).toBeNull();

  expect(log.blockFor("https://c.test/x")).toStrictEqual(img);
});

test("misses a URL that does not parse", () => {
  const log = createCspBlockLog();

  log.record("https://cdn.app.test", img);

  expect(log.blockFor("not a url")).toBeNull();
});
