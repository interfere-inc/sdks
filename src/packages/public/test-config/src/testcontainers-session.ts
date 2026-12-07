// WARNING: every Testcontainers process on a host shares the newest Ryuk and its sshd port forwarder, and Ryuk removes them RYUK_RECONNECTION_TIMEOUT (10 s by default) after its last client leaves; a process whose first container call lands later than that after the previous one exits joins a session being pruned, and its forwarder connection is refused (interfere-tvw.17.482). Call this before the first container starts in every process that can start one.
export function keepSharedTestcontainersSession() {
  process.env["TESTCONTAINERS_RYUK_RECONNECTION_TIMEOUT"] ??= "5m";
}
