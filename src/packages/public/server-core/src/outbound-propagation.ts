import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { context } from "@opentelemetry/api";
import type { TextMapPropagator, TextMapSetter } from "@opentelemetry/api";

import { contain } from "./contain.js";
import { parseMessage } from "./http-metrics.js";
import type { UndiciRequest } from "./http-metrics.js";

function headerNames(request: UndiciRequest) {
  const { headers } = request;

  if (!Array.isArray(headers)) {
    return null;
  }

  return new Set(
    headers
      .filter((_, index) => index % 2 === 0)
      .map((name) => name.toLowerCase()),
  );
}

/**
 * Adds trace context to Node `fetch` requests for the target origins, from
 * the span active when the request is created. It listens to undici's
 * `undici:request:create` channel, creates no spans and never replaces a
 * header the request already carries. Returns a function that removes it.
 */
export function installOutboundPropagation(
  propagator: TextMapPropagator,
  targets: readonly RegExp[],
) {
  // oxlint-disable-next-line anti-slop/no-unknown-parameters -- diagnostics_channel publishes untyped messages; parseMessage narrows them.
  function onCreate(message: unknown) {
    contain("outbound trace propagation", () => {
      const request = parseMessage(message)?.request;

      if (request?.addHeader === undefined || request.origin === undefined) {
        return;
      }

      const url = `${request.origin.toString()}${request.path ?? ""}`;

      if (
        !targets.some((target) =>
          new RegExp(target.source, target.flags).test(url),
        )
      ) {
        return;
      }

      const present = headerNames(request);

      if (present === null) {
        return;
      }

      const setter: TextMapSetter<UndiciRequest> = {
        set(carrier, name, value) {
          if (!present.has(name.toLowerCase())) {
            carrier.addHeader?.(name, value);
          }
        },
      };

      propagator.inject(context.active(), request, setter);
    });
  }

  subscribe("undici:request:create", onCreate);

  return () => {
    unsubscribe("undici:request:create", onCreate);
  };
}
