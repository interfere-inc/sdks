import { describe, expect, test } from "vitest";

import { resourceLoadOutcome } from "./load-outcome.js";

const entry = {
  deliveryType: "",
  duration: 12.4,
  encodedBodySize: 7,
  initiatorType: "img",
  nextHopProtocol: "h2",
  responseStatus: 404,
  transferSize: 307,
};

describe("a resource load outcome", () => {
  test("an HTTP error status records the status, sizes and initiator", () => {
    expect(resourceLoadOutcome(entry, null)).toStrictEqual({
      "http.response.status_code": 404,
      "interfere.load.duration_ms": 12,
      "interfere.load.encoded_body_size": 7,
      "interfere.load.failure": "http_status",
      "interfere.load.initiator_type": "img",
      "interfere.load.transfer_size": 307,
      "network.protocol.name": "http",
      "network.protocol.version": "2",
    });
  });

  test("a zero-byte success keeps its zero body size", () => {
    expect(
      resourceLoadOutcome(
        { ...entry, encodedBodySize: 0, responseStatus: 200, transferSize: 0 },
        null,
      ),
    ).toMatchObject({
      "http.response.status_code": 200,
      "interfere.load.encoded_body_size": 0,
      "interfere.load.failure": "rejected_response",
      "interfere.load.transfer_size": 0,
    });
  });

  test("a response the browser hides records no status", () => {
    const outcome = resourceLoadOutcome({ ...entry, responseStatus: 0 }, null);

    expect(outcome).toMatchObject({
      "interfere.load.failure": "no_status",
      "interfere.load.initiator_type": "img",
    });

    expect(outcome).not.toHaveProperty("http.response.status_code");
  });

  test("a cached response records its delivery type", () => {
    expect(
      resourceLoadOutcome({ ...entry, deliveryType: "cache" }, null),
    ).toMatchObject({ "interfere.load.delivery_type": "cache" });
  });

  test("a network delivery has no delivery type", () => {
    expect(resourceLoadOutcome(entry, null)).not.toHaveProperty(
      "interfere.load.delivery_type",
    );
  });

  test("a load with no timing entry records only the failure", () => {
    expect(resourceLoadOutcome(null, null)).toStrictEqual({
      "interfere.load.failure": "no_timing_entry",
    });
  });

  test("an enforced CSP block names the directive and overrides the failure", () => {
    expect(
      resourceLoadOutcome(null, {
        effectiveDirective: "img-src",
        violatedDirective: "img-src 'self'",
      }),
    ).toStrictEqual({
      "interfere.csp.effective_directive": "img-src",
      "interfere.csp.violated_directive": "img-src 'self'",
      "interfere.load.failure": "csp_blocked",
    });
  });

  test("a CSP block outranks the status the entry carries", () => {
    expect(
      resourceLoadOutcome(
        { ...entry, responseStatus: 0 },
        { effectiveDirective: "script-src", violatedDirective: "script-src" },
      ),
    ).toMatchObject({
      "interfere.csp.effective_directive": "script-src",
      "interfere.load.failure": "csp_blocked",
      "interfere.load.initiator_type": "img",
    });
  });
});
