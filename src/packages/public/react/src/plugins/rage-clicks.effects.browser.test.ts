import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
} from "@opentelemetry/sdk-trace";
import { HttpResponse, http } from "msw";

import { createPluginContext } from "../../test/fixtures/plugin/context.js";
import { worker } from "../../test/msw.js";
import rageClicksPlugin from "./rage-clicks.js";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

const EFFECT_WINDOW_MS = 600;

function simulateClick(el: Element, x: number, y: number, detail = 0) {
  el.dispatchEvent(
    new MouseEvent("click", { bubbles: true, clientX: x, clientY: y, detail }),
  );
}

function rage(el: Element, detail = false) {
  for (let click = 1; click <= 3; click += 1) {
    simulateClick(el, 100, 100, detail ? click : 0);

    vi.advanceTimersByTime(50);
  }
}

describe("rage-clicks plugin effects", () => {
  let ctx: ReturnType<typeof createPluginContext>;
  let cleanup: (() => void) | undefined;
  let target: HTMLDivElement;
  let exporter: InMemorySpanExporter;

  beforeEach(() => {
    vi.useFakeTimers();

    target = document.createElement("div");

    document.body.append(target);

    exporter = new InMemorySpanExporter();

    ctx = createPluginContext([new SimpleSpanProcessor({ exporter })]);
  });

  afterEach(() => {
    cleanup?.();

    vi.useRealTimers();

    target.remove();
  });

  function rageClickSpans() {
    return exporter.getFinishedSpans().filter((s) => s.name === "rage_click");
  }

  describe("selection gestures", () => {
    test("triple-click selecting text emits nothing", () => {
      const paragraph = document.createElement("p");

      paragraph.textContent = "Some selectable paragraph text";

      document.body.append(paragraph);

      cleanup = rageClicksPlugin.setup(ctx);

      globalThis.getSelection()?.selectAllChildren(paragraph);

      rage(paragraph, true);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()).toHaveLength(0);

      globalThis.getSelection()?.removeAllRanges();

      paragraph.remove();
    });

    test("triple-click selecting a text field value emits nothing", () => {
      const input = document.createElement("input");

      input.value = "typed value";

      document.body.append(input);

      cleanup = rageClicksPlugin.setup(ctx);

      input.select();

      rage(input, true);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()).toHaveLength(0);

      input.remove();
    });
  });

  describe("click effect", () => {
    test("a dead button records effect=none, interactive=true and the route", () => {
      const button = document.createElement("button");

      button.textContent = "Save";

      document.body.append(button);

      cleanup = rageClicksPlugin.setup(ctx);

      rage(button);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()).toHaveLength(1);

      expect(rageClickSpans()[0]?.attributes).toMatchObject({
        "ui.rage_click.effect": "none",
        "ui.rage_click.interactive": true,
        "ui.rage_click.route": globalThis.location.pathname,
      });

      button.remove();
    });

    test("clicks that navigate record effect=navigation", () => {
      const link = document.createElement("a");

      link.href = "#";

      link.textContent = "Next";

      link.addEventListener("click", (event) => {
        event.preventDefault();

        history.pushState({}, "", "/rage-click-next/12345");
      });

      document.body.append(link);

      const before = globalThis.location.href;

      cleanup = rageClicksPlugin.setup(ctx);

      rage(link);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()[0]?.attributes).toMatchObject({
        "ui.rage_click.effect": "navigation",
        "ui.rage_click.interactive": true,
      });

      history.replaceState({}, "", before);

      link.remove();
    });

    test("clicks that change the DOM next to the target record effect=dom", () => {
      const wrapper = document.createElement("div");

      const button = document.createElement("button");

      wrapper.append(button);

      button.addEventListener("click", () => {
        wrapper.append(document.createElement("span"));
      });

      document.body.append(wrapper);

      cleanup = rageClicksPlugin.setup(ctx);

      rage(button);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()[0]?.attributes).toMatchObject({
        "ui.rage_click.effect": "dom",
      });

      wrapper.remove();
    });

    test("clicks that move focus to another element record effect=focus", () => {
      const button = document.createElement("button");

      const input = document.createElement("input");

      button.addEventListener("click", () => {
        input.focus();
      });

      document.body.append(button, input);

      cleanup = rageClicksPlugin.setup(ctx);

      rage(button);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()[0]?.attributes).toMatchObject({
        "ui.rage_click.effect": "focus",
      });

      button.remove();

      input.remove();
    });

    test("clicks that start a request record effect=request", async () => {
      expect.hasAssertions();

      vi.useRealTimers();

      worker.use(
        http.get("/rage-click-effect", () => HttpResponse.json({ ok: true })),
      );

      const button = document.createElement("button");

      button.addEventListener("click", () => {
        void fetch("/rage-click-effect");
      });

      document.body.append(button);

      cleanup = rageClicksPlugin.setup(ctx);

      for (let click = 0; click < 3; click += 1) {
        simulateClick(button, 100, 100);
      }

      await vi.waitFor(() => expect(rageClickSpans()).toHaveLength(1), {
        timeout: 3000,
      });

      expect(rageClickSpans()[0]?.attributes).toMatchObject({
        "ui.rage_click.effect": "request",
      });

      button.remove();
    });

    test("a pointer-styled div with no handler counts as interactive", () => {
      const card = document.createElement("div");

      card.style.cursor = "pointer";

      card.textContent = "Open";

      document.body.append(card);

      cleanup = rageClicksPlugin.setup(ctx);

      rage(card);

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()[0]?.attributes).toMatchObject({
        "ui.rage_click.effect": "none",
        "ui.rage_click.interactive": true,
      });

      card.remove();
    });

    test("cleanup before the window ends emits nothing", () => {
      cleanup = rageClicksPlugin.setup(ctx);

      rage(target);

      cleanup?.();

      cleanup = undefined;

      vi.advanceTimersByTime(EFFECT_WINDOW_MS);

      expect(rageClickSpans()).toHaveLength(0);
    });
  });
});
