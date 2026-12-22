/* oxlint-disable import/no-default-export */
import { omitUndefined } from "@interfere/helpers/omit-undefined";

import {
  closestActionable,
  describeActionable,
} from "../internal/dom/actionable.js";
import type { PrivacyPolicy } from "../internal/dom/privacy.js";
import { normalizePath } from "../internal/otel/normalize-path.js";
import { watchSubmissions } from "./repeated-submit.js";
import type { Plugin } from "./lib/types.js";

const CLICK_THRESHOLD = 3;

const TIME_WINDOW_MS = 800;

const PROXIMITY_PX = 30;

const EFFECT_WINDOW_MS = 500;

const NEAR_ANCESTOR_LEVELS = 2;

const SDK_REQUEST_PATH = /\/(?:drain\/v1|v3\/session)(?:\/|$)/u;

const TEXT_FIELD_TYPES = new Set([
  "",
  "email",
  "number",
  "password",
  "search",
  "tel",
  "text",
  "url",
]);

const TRACER_NAME = "@interfere/react/rage-clicks";

interface Click {
  target: WeakRef<Element> | null;
  ts: number;
  x: number;
  y: number;
}

interface Watch {
  activeElement: WeakRef<Element> | null;
  dom: boolean;
  href: string;
  request: boolean;
  snapshot: string | null;
  requests: PerformanceObserver | null;
  scope: WeakRef<Element> | null;
}

function distance(a: Click, b: Click) {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

function isTextField(el: Element) {
  return (
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLInputElement && TEXT_FIELD_TYPES.has(el.type))
  );
}

function hasOwnText(el: Element) {
  return [...el.childNodes].some(
    (node) =>
      node.nodeType === Node.TEXT_NODE &&
      (node.textContent?.trim() ?? "") !== "",
  );
}

function looksClickable(el: Element) {
  return (
    el.hasAttribute("tabindex") ||
    el.hasAttribute("onclick") ||
    getComputedStyle(el).cursor === "pointer"
  );
}

function isInteractive(el: Element | null) {
  if (!el) {
    return false;
  }

  const actionable = closestActionable(el);

  if (actionable) {
    return !isTextField(actionable);
  }

  return looksClickable(el);
}

function hasSelection(el: Element | null) {
  if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
    try {
      if (el.selectionStart !== el.selectionEnd) {
        return true;
      }
    } catch {
      return false;
    }
  }

  const selection = globalThis.getSelection();

  return Boolean(selection && !selection.isCollapsed);
}

function isSelectionGesture(el: Element | null) {
  if (!el || isInteractive(el)) {
    return false;
  }

  if (hasSelection(el)) {
    return true;
  }

  return !looksClickable(el) && hasOwnText(el);
}

function nearScope(el: Element | null) {
  let scope = el;

  for (let level = 0; level < NEAR_ANCESTOR_LEVELS; level += 1) {
    const parent: Element | null = scope?.parentElement ?? null;

    if (
      !parent ||
      parent === document.body ||
      parent === document.documentElement
    ) {
      break;
    }

    scope = parent;
  }

  return scope;
}

function describeTarget(el: Element | null, policy: PrivacyPolicy) {
  if (!el) {
    return { selector: "unknown", text: "" };
  }

  const { id, label, privacy, tag, text = "" } = describeActionable(el, policy);
  const classes = privacy ? [] : [...el.classList].slice(0, 3);

  return {
    label,
    privacy,
    selector: id ? `#${id}` : [tag, ...classes].join("."),
    text,
  };
}

function startWatch(el: Element | null) {
  const scope = nearScope(el);

  const watch: Watch = {
    activeElement: null,
    dom: false,
    href: globalThis.location.href,
    request: false,
    snapshot: null,
    requests: null,
    scope: scope ? new WeakRef(scope) : null,
  };

  const active = document.activeElement;

  watch.activeElement = active ? new WeakRef(active) : null;

  return watch;
}

function observeWatch(watch: Watch) {
  watch.snapshot = domSignature(watch);

  try {
    watch.requests = new PerformanceObserver((list) => {
      readEntries(watch, list.getEntries());
    });

    watch.requests.observe({ type: "resource" });
  } catch {
    watch.requests = null;
  }
}

function domSignature(watch: Watch) {
  const scope = watch.scope?.deref();

  return `${scope?.outerHTML ?? ""}|${document.body.childNodes.length}`;
}

function readEntries(watch: Watch, entries: PerformanceEntryList) {
  for (const entry of entries) {
    if (
      entry instanceof PerformanceResourceTiming &&
      (entry.initiatorType === "fetch" ||
        entry.initiatorType === "xmlhttprequest") &&
      !SDK_REQUEST_PATH.test(
        new URL(entry.name, globalThis.location.href).pathname,
      )
    ) {
      watch.request = true;
    }
  }
}

function collect(watch: Watch) {
  if (watch.snapshot !== null && domSignature(watch) !== watch.snapshot) {
    watch.dom = true;
  }

  readEntries(watch, watch.requests?.takeRecords() ?? []);
}

function stopWatch(watch: Watch) {
  watch.requests?.disconnect();
}

function focusMoved(watch: Watch, target: Element | null) {
  const now = document.activeElement;
  const before = watch.activeElement?.deref() ?? null;

  if (!now || now === before || now === document.body) {
    return false;
  }

  return !target || !(now === target || target.contains(now));
}

function effectOf(watch: Watch, target: Element | null, unloading: boolean) {
  collect(watch);

  if (unloading || globalThis.location.href !== watch.href) {
    return "navigation";
  }

  if (watch.request) {
    return "request";
  }

  if (watch.dom) {
    return "dom";
  }

  return focusMoved(watch, target) ? "focus" : "none";
}

const rageClicksPlugin: Plugin = {
  name: "rage-clicks",

  setup(ctx) {
    const stopSubmissions = watchSubmissions(ctx);

    const clicks: Click[] = [];

    let watch: Watch | null = null;

    let idle: ReturnType<typeof setTimeout> | undefined;

    let pending: (() => void) | null = null;

    let emitTimer: ReturnType<typeof setTimeout> | undefined;

    const dropWatch = () => {
      clearTimeout(idle);

      idle = undefined;

      if (watch) {
        stopWatch(watch);

        watch = null;
      }
    };

    const onClick = (event: MouseEvent) => {
      if (pending) {
        return;
      }

      const now = Date.now();
      const element = event.target instanceof Element ? event.target : null;

      while (clicks.length > 0 && now - (clicks[0]?.ts ?? 0) > TIME_WINDOW_MS) {
        clicks.shift();
      }

      if (clicks.length === 0) {
        dropWatch();

        watch = startWatch(element);
      } else if (watch?.snapshot === null) {
        observeWatch(watch);
      }

      clicks.push({
        target: element ? new WeakRef(element) : null,
        ts: now,
        x: event.clientX,
        y: event.clientY,
      });

      clearTimeout(idle);

      idle = setTimeout(dropWatch, TIME_WINDOW_MS + EFFECT_WINDOW_MS);

      if (clicks.length < CLICK_THRESHOLD) {
        return;
      }

      const [anchor] = clicks;

      if (!anchor) {
        return;
      }

      const clustered = clicks.filter(
        (c) => distance(anchor, c) <= PROXIMITY_PX,
      );

      if (clustered.length < CLICK_THRESHOLD) {
        return;
      }

      const last = clustered.at(-1);

      if (!last) {
        return;
      }

      const targetElement = last.target?.deref() ?? null;

      clicks.length = 0;

      if (targetElement && isSelectionGesture(targetElement)) {
        dropWatch();

        return;
      }

      const interactive = targetElement ? isInteractive(targetElement) : false;

      const target = describeTarget(targetElement, ctx.privacyPolicy);

      const attributes = {
        "ui.event_type": "rage_click",
        "ui.rage_click.count": clustered.length,
        "ui.rage_click.interactive": interactive,
        "ui.rage_click.route": normalizePath(globalThis.location.pathname),
        "ui.rage_click.selector": target.selector,
        "ui.rage_click.text": target.text,
        "ui.rage_click.time_window_ms": last.ts - anchor.ts,
        "ui.rage_click.x": last.x,
        "ui.rage_click.y": last.y,
        "ui.target.label": target.label,
        "ui.target.privacy": target.privacy,
      };

      const finished = watch;

      const targetRef = targetElement ? new WeakRef(targetElement) : null;

      clearTimeout(idle);

      const emit = (unloading: boolean) => {
        clearTimeout(emitTimer);

        pending = null;

        const effect = finished
          ? effectOf(finished, targetRef?.deref() ?? null, unloading)
          : "none";

        if (finished) {
          stopWatch(finished);
        }

        if (watch === finished) {
          watch = null;
        }

        ctx
          .getTracer(TRACER_NAME)
          .startSpan("rage_click", {
            attributes: omitUndefined({
              ...attributes,
              "ui.rage_click.effect": effect,
            }),
          })
          .end();
      };

      emitTimer = setTimeout(() => {
        emit(false);
      }, EFFECT_WINDOW_MS);

      pending = () => {
        emit(true);
      };
    };

    const onPageHide = () => {
      pending?.();
    };

    document.addEventListener("click", onClick, { capture: true });

    globalThis.addEventListener("pagehide", onPageHide);

    return () => {
      stopSubmissions();

      document.removeEventListener("click", onClick, { capture: true });

      globalThis.removeEventListener("pagehide", onPageHide);

      dropWatch();

      clearTimeout(emitTimer);

      pending = null;
    };
  },
};

export default rageClicksPlugin;
