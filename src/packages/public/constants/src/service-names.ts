/**
 * Historical SDK service names retained for recognizing existing telemetry.
 */
export const SDK_DEFAULT_SERVICE_NAMES = {
  elysia: "elysia-app",
  next: "interfere-sdk-next-server",
  nextEdge: "interfere-sdk-next-edge",
  node: "node-app",
  react: "interfere-sdk",
  vite: "interfere-sdk-vite-server",
} as const;

export const SDK_DEFAULT_SERVICE_NAMESPACE = "interfere";
