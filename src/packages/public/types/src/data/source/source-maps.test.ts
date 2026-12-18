import { runInNewContext } from "node:vm";
import * as z from "zod";
import {
  completeSourceMapsRequest,
  debugIdRuntimeSnippet,
  findSourceMapUrlComment,
  injectDebugIdIntoJs,
  readDebugIdFromJs,
} from "./source-maps";
import { describe, expect, test } from "vitest";

const debugRegistrySchema = z.object({
  _debugIds: z.record(z.string(), z.string()),
});

describe(debugIdRuntimeSnippet, () => {
  test("registers the stack under globalThis._debugIds", () => {
    const sandbox = {};
    const debugId = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

    runInNewContext(debugIdRuntimeSnippet(debugId), sandbox);

    const { _debugIds: registry } = debugRegistrySchema.parse(sandbox);

    expect(registry).toBeDefined();
    expect(Object.values(registry)).toContain(debugId);
  });

  test("rejects debug IDs that cannot be embedded as a JS string literal", () => {
    expect(() => debugIdRuntimeSnippet('abc";throw new Error();')).toThrow(
      "debugId must be hex and dashes only",
    );
  });
});

describe(readDebugIdFromJs, () => {
  test("reads the last spec debugId comment", () => {
    expect(
      readDebugIdFromJs(
        [
          "console.log('first');",
          "//# debugId=11111111-1111-1111-1111-111111111111",
          "console.log('second');",
          "//# debugId=22222222-2222-2222-2222-222222222222",
        ].join("\n"),
      ),
    ).toBe("22222222-2222-2222-2222-222222222222");
  });

  test("returns null when the chunk has no spec debugId comment", () => {
    expect(readDebugIdFromJs("console.log('chunk');")).toBeNull();
  });
});

describe(injectDebugIdIntoJs, () => {
  const debugId = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

  test("injects the runtime registry snippet and debugId before sourceMappingURL", () => {
    const output = injectDebugIdIntoJs(
      "console.log('chunk');\n//# sourceMappingURL=app.js.map",
      debugId,
    );

    const lines = output.split("\n");

    expect(lines.at(-1)).toBe("//# sourceMappingURL=app.js.map");
    expect(output).toContain("new e.Error");
    expect(output).toContain(`_debugIds[n]="${debugId}"`);
    expect(lines.indexOf(`//# debugId=${debugId}`)).toBe(lines.length - 2);
  });

  test("registers the injected debugId at runtime without moving sourceMappingURL", () => {
    const sandbox = {};

    const output = injectDebugIdIntoJs(
      "void 0;\n//# sourceMappingURL=app.js.map",
      debugId,
    );

    runInNewContext(output, sandbox);

    const { _debugIds: registry } = debugRegistrySchema.parse(sandbox);

    expect(output.split("\n").at(-1)).toBe("//# sourceMappingURL=app.js.map");
    expect(Object.values(registry)).toContain(debugId);
  });

  test("replaces an existing debugId comment instead of duplicating it", () => {
    const output = injectDebugIdIntoJs(
      [
        "console.log('chunk');",
        "//# debugId=11111111-1111-1111-1111-111111111111",
        "//# sourceMappingURL=app.js.map",
      ].join("\n"),
      debugId,
    );

    expect(output.match(/\/\/# debugId=/gu)).toHaveLength(1);
    expect(readDebugIdFromJs(output)).toBe(debugId);
    expect(output).not.toContain("_debugIds[n]=");
  });

  test("appends the runtime registry when sourceMappingURL is absent", () => {
    const output = injectDebugIdIntoJs("console.log('chunk');", debugId);

    expect(output).toContain("console.log('chunk');");
    expect(output).toContain(`_debugIds[n]="${debugId}"`);
    expect(output.endsWith(`//# debugId=${debugId}`)).toBe(true);
  });

  test("re-syncs its own runtime carrier when the debugId is overwritten", () => {
    const idB = "11111111-2222-3333-4444-555555555555";

    const once = injectDebugIdIntoJs(
      "void 0;\n//# sourceMappingURL=app.js.map",
      debugId,
    );

    const twice = injectDebugIdIntoJs(once, idB);

    expect(twice.match(/\/\/# debugId=/gu)).toHaveLength(1);
    expect(readDebugIdFromJs(twice)).toBe(idB);
    expect(twice).toContain(`_debugIds[n]="${idB}"`);
    expect(twice).not.toContain(debugId);
  });

  test("registers the overwritten id, not the original, at runtime", () => {
    const idB = "11111111-2222-3333-4444-555555555555";
    const sandbox = {};

    const once = injectDebugIdIntoJs(
      "void 0;\n//# sourceMappingURL=app.js.map",
      debugId,
    );

    const twice = injectDebugIdIntoJs(once, idB);

    runInNewContext(twice, sandbox);

    const { _debugIds: registry } = debugRegistrySchema.parse(sandbox);

    expect(Object.values(registry)).toContain(idB);
    expect(Object.values(registry)).not.toContain(debugId);
  });
});

test.each(["webpack", "turbopack", "rollup", "rolldown", "tsc"])(
  "source-map finalize accepts bundler %s",
  (bundler) => {
    expect(
      completeSourceMapsRequest.safeParse({ bundler, files: [] }).success,
    ).toBe(true);
  },
);

describe(findSourceMapUrlComment, () => {
  test("skips a debug ID comment that follows the URL", () => {
    const source =
      "console.log(1);\n//# sourceMappingURL=page.js.map\n//# debugId=0aa6233b-0a3f-44fa-94a2-e320212ed075\n";

    expect(findSourceMapUrlComment(source)?.url).toBe("page.js.map");
  });

  test("returns the offsets of the comment itself", () => {
    const source = "a();\r\n  //# sourceMappingURL=a.js.map  \r\n\r\n";
    const comment = findSourceMapUrlComment(source);

    expect(comment).toMatchObject({ url: "a.js.map" });

    expect(source.slice(comment?.start, comment?.end)).toBe(
      "//# sourceMappingURL=a.js.map  ",
    );
  });

  test.each([
    [
      "the legacy //@ prefix",
      "a();\n//@ sourceMappingURL=a.js.map",
      "a.js.map",
    ],
    ["a line separator", "a();\u2028//# sourceMappingURL=a.js.map", "a.js.map"],
    ["an empty URL", "a();\n//# sourceMappingURL=", ""],
  ])("reads %s", (_name, source, url) => {
    expect(findSourceMapUrlComment(source)?.url).toBe(url);
  });

  test.each([
    ["code after the comment", "//# sourceMappingURL=a.js.map\na();"],
    [
      "a quote in a trailing comment",
      "//# sourceMappingURL=a.js.map\n// it's done",
    ],
    ["a block comment close", "//# sourceMappingURL=a.js.map */"],
    ["a template literal", "let a = `\n//# sourceMappingURL=a.js.map\n// `"],
    ["no comment", "a();\n"],
  ])("returns null for %s", (_name, source) => {
    expect(findSourceMapUrlComment(source)).toBeNull();
  });
});
