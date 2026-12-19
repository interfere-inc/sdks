const KEY_PREFIX = "interfere:replay_seq:";

function sessionStore() {
  try {
    const store = globalThis.sessionStorage;
    const probe = "__interfere_replay_seq_probe__";

    store.setItem(probe, "1");

    store.removeItem(probe);

    return store;
  } catch {
    return null;
  }
}

interface SequenceState {
  sessionId: string | null;
  next: number;
}

function parseState(raw: string | null | undefined) {
  if (!raw) {
    return null;
  }

  const separator = raw.lastIndexOf(":");
  const next = Number(separator === -1 ? raw : raw.slice(separator + 1));

  if (!Number.isSafeInteger(next) || next < 0) {
    return null;
  }

  return {
    sessionId: separator === -1 ? null : raw.slice(0, separator),
    next,
  } satisfies SequenceState;
}

function counts(state: SequenceState, sessionId: string) {
  return state.sessionId === null || state.sessionId === sessionId;
}

export interface SegmentSequence {
  take: (sessionId: string) => number;
}

/** Segment ids per window, restarting from zero for each new session id. */
export function createSegmentSequence(windowId: string) {
  const key = `${KEY_PREFIX}${windowId}`;
  const store = sessionStore();

  let current: SequenceState = parseState(store?.getItem(key)) ?? {
    sessionId: null,
    next: 0,
  };

  return {
    take(sessionId) {
      const persisted = parseState(store?.getItem(key));

      let seq = counts(current, sessionId) ? current.next : 0;

      if (persisted && counts(persisted, sessionId) && persisted.next > seq) {
        seq = persisted.next;
      }

      current = { sessionId, next: seq + 1 };

      store?.setItem(key, `${sessionId}:${current.next}`);

      return seq;
    },
  } satisfies SegmentSequence;
}
