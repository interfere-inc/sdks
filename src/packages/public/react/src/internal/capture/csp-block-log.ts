const DEFAULT_CAP = 20;

export interface CspBlock {
  readonly effectiveDirective: string;
  readonly violatedDirective: string;
}

export interface CspBlockLog {
  blockFor: (url: string) => CspBlock | null;
  record: (blockedUri: string, block: CspBlock) => void;
}

function withoutFragment(url: string) {
  const index = url.indexOf("#");

  return index === -1 ? url : url.slice(0, index);
}

function originOf(url: string) {
  try {
    const { origin } = new URL(url);

    return origin === "null" ? null : origin;
  } catch {
    return null;
  }
}

/**
 * Remembers the enforced CSP violations the page reported, newest last, so a
 * failed load can name the directive that blocked it. The browser reports a
 * blocked URI as the full URL, or only its origin after a cross-origin
 * redirect; keywords such as `inline` never match a URL.
 */
export function createCspBlockLog(cap = DEFAULT_CAP) {
  const blocks = new Map<string, CspBlock>();

  return {
    blockFor: (url: string) => {
      const exact = blocks.get(withoutFragment(url));

      if (exact) {
        return exact;
      }

      const origin = originOf(url);

      return origin === null ? null : (blocks.get(origin) ?? null);
    },
    record: (blockedUri: string, block: CspBlock) => {
      const key = withoutFragment(blockedUri);

      blocks.delete(key);

      blocks.set(key, block);

      for (const oldest of blocks.keys()) {
        if (blocks.size <= cap) {
          break;
        }

        blocks.delete(oldest);
      }
    },
  } satisfies CspBlockLog;
}
