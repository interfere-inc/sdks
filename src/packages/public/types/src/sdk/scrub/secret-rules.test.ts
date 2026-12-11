import { describe, expect, test } from "vitest";

import { scrubJson } from "./scrub.ts";

const ALNUM = "aB3dE5gH7jK9mN2pQ4sT6vW8yZ1cF0hL";
const WORD = "aB3dE5gH7jK9mN2pQ4sT6vW8yZ1cF0hL_-";
const LETTERS = "aBcDeFgHjKmNpQsTvWyZcFhLrXtUq";
const HEX = "a1b2c3d4e5f60789";

function fill(length: number, alphabet = ALNUM) {
  return Array.from(
    { length },
    (_unused, index) => alphabet[(index * 7 + 3) % alphabet.length],
  ).join("");
}

const pem = [
  "-----BEGIN RSA PRIVATE KEY-----",
  `MIIEowIBAAKCAQEA${fill(160)}`,
  "-----END RSA PRIVATE KEY-----",
].join("\n");

function servicePrincipalToken() {
  for (let padding = 0; padding < 3; padding += 1) {
    const encoded = btoa(
      JSON.stringify({
        email: "svc@acme.lcl",
        secretKey: "A3-C4ZJMN-PQTZTL-HGL84-G64M7-KVZRN-4ZVP6",
        srpX: fill(64, HEX),
        pad: "x".repeat(padding),
      }),
    );

    if (/fQ={0,2}$/u.test(encoded)) {
      return `ops_${encoded}`;
    }
  }

  throw new Error("No token ending in fQ");
}

const families = [
  [
    "aws",
    `aws_secret_access_key = "${fill(40, "aB3dE5gH7jK9mN2pQ4sT6vW8yZ1cF0hL/+")}"`,
    fill(40, "aB3dE5gH7jK9mN2pQ4sT6vW8yZ1cF0hL/+").slice(0, 24),
  ],
  ["privatekey", pem, "MIIEowIBAAKCAQEA"],
  ["npm", `npm_${fill(36)}`, "npm_"],
  [
    "basicauth",
    "https://deploybot:k9Xv2mQpL7@registry.acme-corp.com",
    "k9Xv2mQpL7",
  ],
  ["slack", `xoxb-123456789012-1234567890123-${fill(24)}`, "xoxb-123456789012"],
  ["sendgrid", `SG.${fill(22)}.${fill(43)}`, "SG."],
  ["shopify", `shpat_${fill(32, HEX)}`, "shpat_"],
  ["github", `ghp_${fill(36)}`, "ghp_"],
  ["gitlab", `glpat-${fill(20)}`, "glpat-"],
  ["grafana", `glc_${fill(40)}`, "glc_"],
  ["openai", `sk-proj-${fill(74, WORD)}T3BlbkFJ${fill(74, WORD)}`, "T3BlbkFJ"],
  ["anthropic", `sk-ant-api03-${fill(95, WORD)}AA`, "sk-ant-api03"],
  ["groq", `gsk_${fill(52)}`, "gsk_"],
  ["huggingface", `hf_${fill(34, LETTERS)}`, "hf_"],
  ["linear", `lin_api_${fill(40)}`, "lin_api_"],
  ["notion", `ntn_12345678901${fill(35)}`, "ntn_"],
  ["1password", servicePrincipalToken(), "ops_ey"],
  [
    "database-connection-string",
    "postgres://appuser:Zx9kQ2mVLw7p@db.internal.acme.io:5432/orders",
    "Zx9kQ2mVLw7p",
  ],
  ["hashicorp-vault", `hvs.${fill(95, WORD)}`, "hvs."],
  ["vercel", `vcp_${fill(40)}`, "vcp_"],
  ["databricks", `dapi${fill(32, HEX)}`, "dapi"],
  ["docker", `dckr_pat_${fill(27)}`, "dckr_pat_"],
  ["figma", `figd_${fill(44)}`, "figd_"],
  ["cloudflare", `cfat_${fill(40)}${fill(8, HEX)}`, "cfat_"],
  ["tailscale", `tskey-api-${fill(12)}-${fill(24)}`, "tskey-api-"],
] as const;

describe("the recommended secretlint rules", () => {
  test.each(families)(
    "masks a %s secret inside a failed response body",
    async (detector, secret, fragment) => {
      const { value, findings } = await scrubJson({
        message: `request failed with ${secret} attached`,
      });

      expect(JSON.stringify(value)).not.toContain(fragment);
      expect(JSON.stringify(value)).toContain("[REDACTED:");

      expect(findings.map((finding) => finding.detector)).toContain(detector);
    },
  );
});
