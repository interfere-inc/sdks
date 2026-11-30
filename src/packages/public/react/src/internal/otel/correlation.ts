import type { Context } from "@opentelemetry/api";
import type { EventLoggerProvider } from "./event-logger.js";

import type { Kernel } from "../kernel.js";
import { installViewTracker } from "./navigation.js";
import { installUserActions } from "./user-actions.js";

export interface ViewCorrelationInput {
  /** Fresh stamped SSR context for the initial page view; null when nothing reads it. */
  documentContext: Context | null;
  kernel: Pick<
    Kernel,
    | "interactions"
    | "isInteractionCaptureEnabled"
    | "isPageEventsCaptureEnabled"
    | "privacyPolicy"
    | "redactUrl"
    | "views"
  >;
  loggerProvider: EventLoggerProvider;
  resolveRoute?: ((pathname: string) => string | undefined) | undefined;
}

/**
 * Runs the view tracker and user actions for one kernel: views rotate on
 * every real URL change and an action id is current while an admitted
 * click or submit dispatches, with or without a tracer. A trusted action
 * opens the kernel's interaction window and a new view closes it.
 * Page-view and user-action events go to the given logger provider.
 */
export function installViewCorrelation(input: ViewCorrelationInput) {
  const { kernel } = input;

  const viewTracker = installViewTracker({
    documentContext: input.documentContext,
    isEnabled: () => kernel.isPageEventsCaptureEnabled(),
    loggerProvider: input.loggerProvider,
    redactUrl: kernel.redactUrl,
    resolveRoute: input.resolveRoute,
    views: kernel.views,
  });

  const disposeUserActions = installUserActions({
    isEnabled: () =>
      kernel.isPageEventsCaptureEnabled() &&
      kernel.isInteractionCaptureEnabled(),
    loggerProvider: input.loggerProvider,
    onAction: () => {
      kernel.interactions.open();
    },
    privacyPolicy: kernel.privacyPolicy,
    redactUrl: kernel.redactUrl,
    resolveRoute: input.resolveRoute,
    views: kernel.views,
  });

  const stopClosingOnView = kernel.views.onStart(() => {
    kernel.interactions.close();
  });

  return {
    dispose: () => {
      stopClosingOnView();

      kernel.interactions.close();

      disposeUserActions();

      viewTracker.dispose();
    },
    recordCurrentView: viewTracker.recordCurrentView,
  };
}
