import { Socket } from "node:net";

export async function keepSharedTestcontainersSession(endpoint: {
  host: string;
  port: number;
  reaperSessionId: string;
}) {
  const socket = new Socket();
  let releasing = false;
  let failure: Error | undefined;

  const closed = new Promise<void>((resolve) => {
    socket.once("close", () => resolve());
  });

  try {
    await new Promise<void>((resolve, reject) => {
      let acknowledged = false;
      let response = "";

      const fail = (error: Error) => {
        failure ??= error;

        socket.destroy();

        reject(error);
      };

      socket.on("error", fail);

      socket.on("close", () => {
        if (!releasing) {
          fail(
            new Error(
              acknowledged
                ? "Ryuk session closed before the run released it"
                : "Ryuk session closed without acknowledging its cleanup filter",
            ),
          );
        }
      });

      socket.setTimeout(4000, () => {
        fail(new Error("Ryuk did not acknowledge its cleanup filter"));
      });

      socket.setEncoding("utf8");

      socket.on("data", (chunk) => {
        if (acknowledged) {
          return;
        }

        response += chunk.toString();

        if (response === "ACK\n" || response === "ACK\r\n") {
          acknowledged = true;

          socket.setTimeout(0);

          resolve();
        } else if (response.includes("\n") || response.length >= 5) {
          fail(
            new Error("Ryuk sent an invalid cleanup filter acknowledgement"),
          );
        }
      });

      socket.connect(endpoint.port, endpoint.host, () => {
        socket.write(
          `label=org.testcontainers.session-id=${endpoint.reaperSessionId}\r\n`,
        );
      });
    });
  } catch (error) {
    socket.destroy();

    await closed;

    throw error;
  }

  return {
    stop: async () => {
      releasing = true;

      socket.destroy();

      await closed;

      if (failure !== undefined) {
        throw failure;
      }
    },
  };
}
