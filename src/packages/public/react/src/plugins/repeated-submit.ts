import { isSessionId } from "@interfere/types/data/session-id";

import { LAST_SUBMIT_KEY } from "../tracking/submit-key.js";
import type { PluginContext } from "./lib/types.js";

const REPEAT_WINDOW_MS = 60_000;

function submitFingerprint(identity: string) {
  let hash = 5381;

  for (const character of identity) {
    hash = Math.imul(hash, 33) + (character.codePointAt(0) ?? 0);
  }

  return String(hash);
}

export function watchSubmissions(ctx: PluginContext) {
  const onSubmit = (event: SubmitEvent) => {
    const form = event.target;
    const button = event.submitter;

    if (!event.isTrusted || !(form instanceof HTMLFormElement) || !button) {
      return;
    }

    const method = button.getAttribute("formmethod") ?? form.method;

    if (method.toLowerCase() !== "post") {
      return;
    }

    const session = ctx.getSessionId();

    if (!isSessionId(session)) {
      return;
    }

    let action;

    try {
      action = new URL(
        button.getAttribute("formaction") ?? form.action,
        document.baseURI,
      );
    } catch {
      return;
    }

    const root = form.id ? document : form;

    const submitters: HTMLElement[] = [
      ...root.querySelectorAll<HTMLButtonElement | HTMLInputElement>(
        'button, input[type="submit"], input[type="image"]',
      ),
    ].filter((control) => control.form === form);

    const submitterIndex = submitters.indexOf(button);

    if (submitterIndex === -1) {
      return;
    }

    const id = submitFingerprint(
      JSON.stringify([
        session,
        ctx.serviceIdentity?.serviceNamespace,
        ctx.serviceIdentity?.serviceName,
        globalThis.location.pathname,
        action.origin,
        action.pathname,
        [...document.forms].indexOf(form),
        submitterIndex,
      ]),
    );

    const windowId = ctx.getWindowId();
    const now = Date.now();
    let previous;

    try {
      previous = localStorage.getItem(LAST_SUBMIT_KEY);

      localStorage.setItem(LAST_SUBMIT_KEY, `${id}:${windowId}:${now}`);
    } catch {
      return;
    }

    if (!previous) {
      return;
    }

    const [lastId, lastWindow, time] = previous.split(":");
    const elapsed = now - Number(time);

    if (
      id === lastId &&
      lastWindow !== windowId &&
      elapsed > 0 &&
      elapsed <= REPEAT_WINDOW_MS
    ) {
      ctx
        .getTracer("@interfere/react/rage-clicks")
        .startSpan("repeated_submit", {
          attributes: {
            "ui.event_type": "repeated_submit",
            "ui.submit.interval_ms": elapsed,
          },
        })
        .end();
    }
  };

  document.addEventListener("submit", onSubmit, { capture: true });

  return () => {
    document.removeEventListener("submit", onSubmit, { capture: true });
  };
}
