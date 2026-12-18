import { omitUndefined } from "@interfere/helpers/omit-undefined";
import { HttpResponse, http } from "msw";
import { worker } from "../../test/msw.js";

/* oxlint-disable typescript/no-unsafe-return */
import type { InMemorySpanExporter } from "@opentelemetry/sdk-trace";

import { setupErrorsPlugin } from "../../test/fixtures/errors.test-utils.js";

import { beforeEach, expect, onTestFinished, test } from "vitest";
import { server } from "vitest/browser";
import * as z from "zod";

const ANY_VIEW_ID: unknown = expect.any(String);

const ANY_NUMBER: unknown = expect.any(Number);

let exporter: InMemorySpanExporter;

beforeEach(() => {
  ({ exporter } = setupErrorsPlugin());
});

const image = { tag: "img", url: "https://cdn.app.test/broken.png" };

const script = { tag: "script", url: "https://cdn.app.test/a.js" };

const css = { tag: "link", url: "https://cdn.app.test/a.css" };

test.each([
  { name: "image", resources: [image], captured: [image] },
  {
    name: "script and stylesheet",
    resources: [script, css],
    captured: [script, css],
  },
  {
    name: "ignored vendor",
    resources: [
      { tag: "script", url: "https://www.googletagmanager.com/gtm.js" },
    ],
    captured: [],
  },
  { name: "non-resource window event", resources: [], captured: [] },
  { name: "duplicate URL", resources: [image, image], captured: [image] },
])("captures only eligible $name errors", async ({ resources, captured }) => {
  expect.hasAssertions();

  for (const { tag, url } of resources) {
    const element = document.createElement(tag);

    worker.use(http.get(url, () => HttpResponse.error()));

    const failed = new Promise<void>((resolve) => {
      element.addEventListener("error", () => resolve(), { once: true });
    });

    if (tag === "link") {
      element.setAttribute("rel", "stylesheet");
    }

    element.setAttribute(tag === "link" ? "href" : "src", url);

    document.body.append(element);

    try {
      // oxlint-disable-next-line no-await-in-loop
      await failed;
    } finally {
      element.remove();
    }
  }

  if (resources.length === 0) {
    const event = new Event("error", { cancelable: true });

    event.preventDefault();

    globalThis.dispatchEvent(event);
  }

  expect(exporter.getFinishedSpans().map((span) => span.events)).toStrictEqual(
    captured.map(({ tag, url }) => {
      const serialized: unknown = expect.stringContaining(
        JSON.stringify({ url, "interfere.resource.tag": tag }).slice(0, -1),
      );

      return [
        expect.objectContaining({
          name: "exception",
          attributes: {
            "exception.type": "ResourceLoadError",
            "exception.message": `Failed to load ${tag}: ${url}`,
            "interfere.exception.kind": "non-error",
            "interfere.exception.serialized": serialized,
            "interfere.exception.handled": false,
            "interfere.exception.mechanism": "auto.browser.resource.error",
            "interfere.view.id": ANY_VIEW_ID,
          },
        }),
      ];
    }),
  );
});

test("redacts sensitive values in resource-load messages by default", async () => {
  const element = document.createElement("img");

  worker.use(
    http.get("https://cdn.app.test/receipt.png", () => HttpResponse.error()),
  );

  const failed = new Promise<void>((resolve) => {
    element.addEventListener("error", () => resolve(), { once: true });
  });

  element.src = "https://cdn.app.test/receipt.png?sig=signed-secret#frag";

  document.body.append(element);

  onTestFinished(() => {
    element.remove();
  });

  await failed;

  const attributes = exporter
    .getFinishedSpans()
    .flatMap((span) => span.events.map((event) => event.attributes));

  const serialized: unknown = expect.stringContaining(
    JSON.stringify({
      url: "https://cdn.app.test/receipt.png?sig=REDACTED#frag",
    }).slice(0, -1),
  );

  expect(attributes).toMatchObject([
    {
      "exception.message":
        "Failed to load img: https://cdn.app.test/receipt.png?sig=REDACTED#frag",
      "interfere.exception.serialized": serialized,
    },
  ]);

  expect(JSON.stringify(attributes)).not.toContain("signed-secret");
});

test.each(["modulepreload", "preload"])(
  "records the rel of a failed %s link without changing its message",
  async (rel) => {
    const url = `https://cdn.app.test/${rel}.js`;
    const element = document.createElement("link");

    worker.use(
      http.get(url, () => new HttpResponse("missing", { status: 404 })),
    );

    const failed = new Promise<void>((resolve) => {
      element.addEventListener("error", () => resolve(), { once: true });
    });

    element.rel = rel;
    element.as = "script";
    element.href = url;

    document.head.append(element);

    onTestFinished(() => {
      element.remove();
    });

    await failed;

    const [attributes] = exporter
      .getFinishedSpans()
      .flatMap((span) => span.events.map((event) => event.attributes));

    expect(attributes?.["exception.message"]).toBe(
      `Failed to load link: ${url}`,
    );

    expect(
      JSON.parse(String(attributes?.["interfere.exception.serialized"])),
    ).toMatchObject({
      url,
      "interfere.resource.tag": "link",
      "interfere.resource.rel": rel,
    });
  },
);

const RECORDED_LOAD = z.record(z.string(), z.union([z.string(), z.number()]));

const engine = server.browser === "webkit" ? "webkit" : "gecko-or-blink";

const timing = {
  "interfere.load.duration_ms": ANY_NUMBER,
  "interfere.load.encoded_body_size": ANY_NUMBER,
  "interfere.load.initiator_type": "script",
  "interfere.load.transfer_size": ANY_NUMBER,
};

test.each([
  {
    name: "an HTTP error status",
    respond: () => new HttpResponse("missing", { status: 404 }),
    outcomes: {
      "gecko-or-blink": {
        ...timing,
        "interfere.load.failure": "http_status",
        "http.response.status_code": 404,
      },
      webkit: { ...timing, "interfere.load.failure": "no_status" },
    },
  },
  {
    name: "a network error",
    respond: () => HttpResponse.error(),
    outcomes: {
      "gecko-or-blink": { ...timing, "interfere.load.failure": "no_status" },
      webkit: { "interfere.load.failure": "no_timing_entry" },
    },
  },
])(
  "records the browser's load outcome for $name",
  async ({ name, respond, outcomes }) => {
    const url = `${location.origin}/chunks/${name.replaceAll(" ", "-")}.js`;
    const element = document.createElement("script");

    worker.use(http.get(url, respond));

    const failed = new Promise<void>((resolve) => {
      element.addEventListener("error", () => resolve(), { once: true });
    });

    element.src = url;

    document.body.append(element);

    onTestFinished(() => {
      element.remove();
    });

    await failed;

    const [serialized] = exporter
      .getFinishedSpans()
      .flatMap((span) => span.events)
      .map((event) => event.attributes?.["interfere.exception.serialized"]);

    const recorded = RECORDED_LOAD.parse(JSON.parse(String(serialized)));

    delete recorded["interfere.load.delivery_type"];

    expect(recorded).toStrictEqual({
      url,
      "interfere.resource.tag": "script",
      ...outcomes[engine],
    });
  },
);

function violate(blockedURI: string, disposition: "enforce" | "report") {
  globalThis.dispatchEvent(
    new SecurityPolicyViolationEvent("securitypolicyviolation", {
      blockedURI,
      disposition,
      documentURI: location.href,
      effectiveDirective: "img-src",
      violatedDirective: "img-src 'self'",
    }),
  );
}

async function failImage(url: string) {
  const element = document.createElement("img");

  worker.use(http.get(url, () => HttpResponse.error()));

  const failed = new Promise<void>((resolve) => {
    element.addEventListener("error", () => resolve(), { once: true });
  });

  element.src = url;

  document.body.append(element);

  onTestFinished(() => {
    element.remove();
  });

  await failed;
}

function resourceLoadEvents() {
  return exporter
    .getFinishedSpans()
    .flatMap((span) => span.events)
    .filter(
      (event) => event.attributes?.["exception.type"] === "ResourceLoadError",
    );
}

function serializedLoad() {
  return String(
    resourceLoadEvents()[0]?.attributes?.["interfere.exception.serialized"],
  );
}

const cspInitiator = engine === "webkit" ? undefined : "img";

test("an enforced CSP violation on the URL links to its failed load", async () => {
  const url = "https://cdn.app.test/csp-blocked.png";

  violate(url, "enforce");

  await failImage(url);

  expect(JSON.parse(serializedLoad())).toMatchObject(
    omitUndefined({
      url,
      "interfere.csp.effective_directive": "img-src",
      "interfere.csp.violated_directive": "img-src 'self'",
      "interfere.load.failure": "csp_blocked",
      "interfere.load.initiator_type": cspInitiator,
    }),
  );
});

test("a CSP violation reported for the origin links to a failed load on it", async () => {
  const url = "https://cdn.app.test/nested/origin-blocked.png";

  violate("https://cdn.app.test", "enforce");

  await failImage(url);

  expect(JSON.parse(serializedLoad())).toMatchObject({
    "interfere.csp.violated_directive": "img-src 'self'",
    "interfere.load.failure": "csp_blocked",
  });
});

test("a report-only CSP violation does not explain a failed load", async () => {
  const url = "https://cdn.app.test/report-only.png";

  violate(url, "report");

  await failImage(url);

  const load: unknown = JSON.parse(serializedLoad());

  expect(load).not.toHaveProperty("interfere.csp.violated_directive");

  expect(load).not.toMatchObject({ "interfere.load.failure": "csp_blocked" });
});

test("a failed load without a CSP violation carries no CSP attributes", async () => {
  await failImage("https://cdn.app.test/no-csp.png");

  const load: unknown = JSON.parse(serializedLoad());

  expect(load).not.toHaveProperty("interfere.csp.violated_directive");

  expect(load).not.toHaveProperty("interfere.csp.effective_directive");
});

test("the CSP link never carries the blocked URL's query", async () => {
  const url = "https://cdn.app.test/private.png";

  violate(`${url}?sig=signed-secret`, "enforce");

  await failImage(`${url}?sig=signed-secret`);

  expect(JSON.stringify(resourceLoadEvents())).not.toContain("signed-secret");
});
