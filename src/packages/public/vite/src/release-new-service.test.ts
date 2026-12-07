import { mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { HttpResponse, http } from "msw";
import { setupServer } from "msw/node";
import { build } from "vite";
import {
  afterAll,
  afterEach,
  beforeAll,
  expect,
  onTestFinished,
  test,
  vi,
} from "vitest";

import { interfere } from "./plugin";
import { releaseBuildOutput } from "./release";

const MILLIS_PER_SECOND = 1000;

const RELEASE_API = "https://vite-release-new-service.test";

const requests: { path: string; service?: { name: string } | undefined }[] = [];

const service = { registered: false };

const serviceRequired = HttpResponse.json(
  {
    code: "RELEASE_SERVICE_REQUIRED",
    message:
      "Service `new-web` is not known to this workspace, so it has no release to publish source maps for. Register its release with `POST /v3/releases` first.",
    service: "collector",
  },
  { status: 401 },
);

const server = setupServer(
  http.get(`${RELEASE_API}/v3/releases/config`, () =>
    service.registered
      ? HttpResponse.json({ org: { id: "org_1", slug: "acme" }, surface: null })
      : serviceRequired.clone(),
  ),
  http.post(`${RELEASE_API}/v3/releases`, async ({ request }) => {
    service.registered = true;

    const body = (await request.json()) as {
      destination: { environment?: string };
      service?: { name: string };
    };

    requests.push({ path: "releases", service: body.service });

    return HttpResponse.json({
      build: { hash: "deadbeef12345678" },
      destination: {
        environment: body.destination.environment ?? "production",
        id: "release_1",
        slug: "rel_deadbeef12345678",
      },
      org: { id: "org_1", slug: "acme" },
      source: { id: "source_1" },
      surface: null,
      token: "irt_new_web",
    });
  }),
  http.post(
    `${RELEASE_API}/v3/releases/:slug/source-maps/sign`,
    async ({ request }) => {
      if (!service.registered) {
        return serviceRequired.clone();
      }

      const body = (await request.json()) as { files: { path: string }[] };

      requests.push({ path: "sign" });

      return HttpResponse.json({
        expiresAt: Math.floor(Date.now() / MILLIS_PER_SECOND) + 600,
        uploads: body.files.map((file) => ({ path: file.path })),
      });
    },
  ),
  http.put(`${RELEASE_API}/v3/releases/:slug/source-maps`, () => {
    requests.push({ path: "upload" });

    return new HttpResponse(null);
  }),
  http.post(
    `${RELEASE_API}/v3/releases/:slug/source-maps/finalize`,
    async ({ request }) => {
      const body = (await request.json()) as { files: unknown[] };

      requests.push({ path: "finalize" });

      return HttpResponse.json({ ok: true, fileCount: body.files.length });
    },
  ),
);

beforeAll(() => {
  server.listen({ onUnhandledFrame: "error" });
});

afterEach(() => {
  requests.length = 0;

  service.registered = false;

  server.resetHandlers();
});

afterAll(() => {
  server.close();
});

async function buildRetained() {
  const root = await mkdtemp(path.join(tmpdir(), "vite-release-new-service-"));

  onTestFinished(async () => rm(root, { recursive: true, force: true }));

  await writeFile(
    path.join(root, "entry.js"),
    "globalThis.ready = () => { throw new Error('boom'); };",
  );

  await writeFile(
    path.join(root, "index.html"),
    '<html><head><script type="module" src="/entry.js"></script></head></html>',
  );

  await build({
    configFile: false,
    root,
    envDir: root,
    logLevel: "silent",
    plugins: [
      interfere({
        serviceName: "new-web",
        buildReceipt: ".cache/receipt.json",
        commitSha: "0123456789abcdef0123456789abcdef01234567",
        sourceMaps: { retain: true },
      }),
    ],
    build: { outDir: "dist", minify: false },
  });

  return root;
}

async function release(root: string) {
  return releaseBuildOutput({
    apiKey: "interfere_ak_deploy",
    apiUrl: RELEASE_API,
    distDir: "dist",
    environment: "production",
    logger: {
      error: vi.fn<(message: string) => void>(),
      info: vi.fn<(message: string) => void>(),
      warn: vi.fn<(message: string) => void>(),
    },
    projectDir: root,
    receipt: ".cache/receipt.json",
  });
}

async function mapsLeft(root: string) {
  return (await readdir(path.join(root, "dist/assets"))).some((file) =>
    file.endsWith(".map"),
  );
}

test("registers the first release of a service the workspace key does not know yet", async () => {
  expect.hasAssertions();

  const root = await buildRetained();

  await expect(release(root)).resolves.toStrictEqual({
    fileCount: 1,
    releaseSlug: "rel_deadbeef12345678",
    releaseToken: "irt_new_web",
    status: "released",
  });

  expect(requests.map((request) => request.path)).toStrictEqual([
    "releases",
    "sign",
    "upload",
    "finalize",
  ]);

  expect(requests[0]?.service).toStrictEqual({ name: "new-web" });

  await expect(mapsLeft(root)).resolves.toBe(false);
});

test("fails without registering a release when the key itself is rejected", async () => {
  expect.hasAssertions();

  const root = await buildRetained();

  server.use(
    http.get(`${RELEASE_API}/v3/releases/config`, () =>
      HttpResponse.json(
        {
          code: "AUTH_AK_INVALID",
          message: "Secret key could not be verified.",
          service: "collector",
        },
        { status: 401 },
      ),
    ),
  );

  await expect(release(root)).resolves.toMatchObject({ status: "failed" });

  expect(requests).toStrictEqual([]);

  await expect(mapsLeft(root)).resolves.toBe(false);
});
