import { isLoopbackHost } from "../network/network-allowlist.ts";
import { HttpNetworkFrame, WebSocketNetworkFrame } from "msw/experimental";

declare module "vitest" {
  interface ProvidedContext {
    networkAllowOrigins?: string[];
  }
}

export function checkUnhandledBrowserFrame(
  frame: { protocol: string },
  page: Pick<Location, "host" | "origin">,
  unexpectedRequests: string[],
  abandoned: ReadonlySet<string> = new Set(),
  allowedOrigins: readonly string[] = [],
) {
  if (frame instanceof WebSocketNetworkFrame) {
    const { url } = frame.data.connection.client;

    if (
      url.host !== page.host &&
      !isLoopbackHost(url.hostname) &&
      !allowedOrigins.includes(url.origin)
    ) {
      unexpectedRequests.push(`WS ${url.href}`);

      throw new Error(`Unexpected WebSocket: ${url.href}`);
    }

    return;
  }

  if (!(frame instanceof HttpNetworkFrame)) {
    throw new TypeError(`Unexpected network protocol: ${frame.protocol}`);
  }

  const { request } = frame.data;
  const url = new URL(request.url);

  if (abandoned.has(`${request.method} ${request.url}`)) {
    return;
  }

  if (
    allowedOrigins.includes(url.origin) ||
    (url.origin === page.origin &&
      (/\.(?:avif|webp|png|jpe?g|gif|svg|ico|wav|mp3|mp4|webm|vtt|woff2?|ttf)$|^\/cdn-cgi\/image\//u.test(
        url.pathname,
      ) ||
        /^(?:\/@(?:fs|id|vite)\/|\/__vitest|\/node_modules\/|\/src\/|\/test\/|\/mockServiceWorker\.js$|\/favicon\.ico$)/u.test(
          url.pathname,
        ) ||
        (url.searchParams.has("browserv") &&
          /\.browser\.test\.[cm]?[jt]sx?$/u.test(url.pathname)))) ||
    /^https:\/\/clerk-[\da-f-]+\.clerk\.accounts\.dev\//u.test(request.url)
  ) {
    return;
  }

  unexpectedRequests.push(`${request.method} ${request.url}`);

  throw new Error(`Unexpected request: ${request.method} ${request.url}`);
}
