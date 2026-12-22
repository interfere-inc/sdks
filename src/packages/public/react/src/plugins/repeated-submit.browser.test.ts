import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
} from "@opentelemetry/sdk-trace";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { createPluginContext } from "../../test/fixtures/plugin/context.js";
import rageClicksPlugin from "./rage-clicks.js";

import { clearStoredSession } from "../tracking/session.js";
import { LAST_SUBMIT_KEY } from "../tracking/submit-key.js";

function newWindow() {
  cleanup?.();

  const ctx = createPluginContext([new SimpleSpanProcessor({ exporter })]);

  cleanup = rageClicksPlugin.setup(ctx);
}

let cleanup: (() => void) | undefined;
let exporter: InMemorySpanExporter;
let form: HTMLFormElement;
let allow: HTMLButtonElement;
let deny: HTMLButtonElement;

beforeEach(() => {
  vi.useFakeTimers();

  exporter = new InMemorySpanExporter();

  newWindow();

  form = document.createElement("form");

  form.method = "post";
  form.action = "/authorize?state=secret";

  allow = document.createElement("button");

  deny = document.createElement("button");

  allow.value = "private";

  form.append(deny, allow);

  form.addEventListener("submit", (event) => event.preventDefault());

  document.body.append(form);
});

afterEach(() => {
  cleanup?.();

  form.remove();

  vi.useRealTimers();
});

function repeats() {
  return exporter
    .getFinishedSpans()
    .filter((span) => span.name === "repeated_submit");
}

test("matches a second authorization across windows without storing request details", () => {
  form.requestSubmit(allow);

  vi.advanceTimersByTime(31_000);

  newWindow();

  form.action = "/authorize?state=other";

  form.requestSubmit(allow);

  expect(repeats()).toHaveLength(1);
  expect(repeats()[0]?.attributes["ui.submit.interval_ms"]).toBe(31_000);

  expect(
    JSON.stringify([
      localStorage.getItem(LAST_SUBMIT_KEY),
      repeats()[0]?.attributes,
    ]),
  ).not.toMatch(/authorize|secret|private|other/u);
});

test("ignores same-window retries, other buttons, expired attempts and rotated sessions", () => {
  form.requestSubmit(allow);

  vi.advanceTimersByTime(10_000);

  form.requestSubmit(allow);

  vi.advanceTimersByTime(1000);

  newWindow();

  form.requestSubmit(deny);

  vi.advanceTimersByTime(120_000);

  newWindow();

  form.requestSubmit(deny);

  clearStoredSession();

  expect(localStorage.getItem(LAST_SUBMIT_KEY)).toBeNull();

  vi.advanceTimersByTime(1000);

  newWindow();

  form.requestSubmit(deny);

  expect(repeats()).toHaveLength(0);
});

test("recognizes a mixed-case POST override on a GET form", () => {
  form.method = "get";

  allow.setAttribute("formmethod", "Post");

  form.requestSubmit(allow);

  vi.advanceTimersByTime(1000);

  newWindow();

  form.requestSubmit(allow);

  expect(repeats()).toHaveLength(1);
});

test.each(["image", "external"])("distinguishes %s submitters", (kind) => {
  form.id = "consent";

  const controls = [allow, deny].map(() => {
    const control = document.createElement("input");

    control.type = kind === "image" ? "image" : "submit";

    control.setAttribute("form", form.id);

    if (kind === "external") {
      form.after(control);
    } else {
      form.append(control);
    }

    return control;
  });

  try {
    for (const control of controls) {
      form.requestSubmit(control);

      vi.advanceTimersByTime(1000);

      newWindow();
    }

    expect(repeats()).toHaveLength(0);

    form.requestSubmit(controls.at(-1));

    expect(repeats()).toHaveLength(1);
  } finally {
    for (const control of controls) {
      control.remove();
    }
  }
});

test("ignores GET forms and respects plugin teardown", () => {
  form.method = "get";

  form.requestSubmit(allow);

  cleanup?.();

  form.method = "post";

  form.requestSubmit(allow);

  expect(localStorage.getItem(LAST_SUBMIT_KEY)).toBeNull();
});
