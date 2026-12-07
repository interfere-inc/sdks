import { HttpResponse, http } from "msw";
import { seedHandlers } from "./browser-network-shared.ts";

const pixel = Uint8Array.from(
  atob(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==",
  ),
  (character) => character.codePointAt(0) ?? 0,
);

function answer(path: string) {
  if (path.endsWith(".vtt")) {
    return new HttpResponse("WEBVTT\n\n", {
      headers: { "content-type": "text/vtt" },
    });
  }

  if (/\.(?:mp4|webm)$/u.test(path)) {
    return new HttpResponse(null, { headers: { "content-type": "video/mp4" } });
  }

  return new HttpResponse(pixel, { headers: { "content-type": "image/png" } });
}

export function stubMedia(...patterns: string[]) {
  seedHandlers(
    ...patterns.map((pattern) =>
      http.get(pattern, ({ request }) => answer(new URL(request.url).pathname)),
    ),
  );
}
