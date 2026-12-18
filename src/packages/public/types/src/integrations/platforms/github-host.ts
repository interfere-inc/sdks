import * as z from "zod";

const HOSTNAME =
  /^(?=.{1,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$/u;

const CLOSED_SUFFIXES = [
  "github.com",
  "ghe.com",
  "githubusercontent.com",
  "githubassets.com",
  "interfere.com",
  "cloudflare.com",
  "cloudflareclient.com",
  "cloudflarestorage.com",
  "cloudflareaccess.com",
  "workers.dev",
  "pages.dev",
  "r2.dev",
  "e2b.app",
  "e2b.dev",
  "googleapis.com",
  "internal",
  "local",
  "localhost",
  "localdomain",
  "lan",
  "home",
  "corp",
  "intranet",
  "arpa",
  "test",
  "example",
  "invalid",
  "onion",
];

export const githubEnterpriseServerHostSchema = z
  .string()
  .toLowerCase()
  .refine(
    (host) =>
      HOSTNAME.test(host) &&
      !CLOSED_SUFFIXES.some(
        (suffix) => host === suffix || host.endsWith(`.${suffix}`),
      ),
    { error: "Enter a public GitHub Enterprise Server hostname" },
  );
