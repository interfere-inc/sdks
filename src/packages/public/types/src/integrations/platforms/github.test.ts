import {
  detectGithubHostFlavor,
  normalizeGithubHost,
  providerFromHost,
  registrableGithubHost,
  resolveGithubHostUrls,
} from "./github.ts";
import { describe, expect, test } from "vitest";

describe(normalizeGithubHost, () => {
  test("trims, lowercases, and strips protocol and path without validating", () => {
    expect(normalizeGithubHost("  HTTPS://GitHub.Acme.com/foo/bar  ")).toBe(
      "github.acme.com",
    );

    expect(normalizeGithubHost("http://github.com")).toBe("github.com");
    expect(normalizeGithubHost("git.acme.test")).toBe("git.acme.test");
    expect(normalizeGithubHost("git.internal")).toBe("git.internal");
  });
});

describe(registrableGithubHost, () => {
  test.each([
    "127.0.0.1",
    "[::1]",
    "2130706433",
    "0x7f000001",
    "127.1",
    "git.acme.com:443",
    "user@git.acme.com",
    "git.acme.com.",
    "git.acme.com?x=1",
    "git.acme.com#x",
    String.raw`git.acme.com\evil`,
    "git.internal",
    "git.local",
    "localhost",
    "api.github.com",
    "ghe.com",
    "api.interfere.com",
    "git.workers.dev",
    "git.googleapis.com",
    "git.cloudflare.com",
  ])("refuses unsafe server host %s", (host) => {
    expect(() => registrableGithubHost(host)).toThrow(
      "Enter a public GitHub Enterprise Server hostname",
    );
  });

  test.each([
    "ghes.eastus.cloudapp.azure.com",
    "ec2-203-0-113-7.compute-1.amazonaws.com",
    "git.azure.com",
    "git.amazonaws.com",
  ])("accepts the cloud provider DNS name %s", (host) => {
    expect(registrableGithubHost(host)).toBe(host);
  });

  test("preserves cloud URL normalization and lowercases server hosts", () => {
    expect(registrableGithubHost("  HTTPS://Acme.ghe.com/foo/bar  ")).toBe(
      "acme.ghe.com",
    );

    expect(registrableGithubHost("http://github.com")).toBe("github.com");
    expect(registrableGithubHost("GitHub.Acme.com")).toBe("github.acme.com");

    expect(registrableGithubHost(" https://git.acme.com/path ")).toBe(
      "git.acme.com",
    );
  });
});

describe(detectGithubHostFlavor, () => {
  test("detects github.com", () => {
    expect(detectGithubHostFlavor("https://github.com")).toBe("github_com");
  });

  test("detects ghe.com cloud hosts", () => {
    expect(detectGithubHostFlavor("acme.ghe.com")).toBe("ghe_cloud");
  });

  test("falls back to ghe_server for self-hosted hosts", () => {
    expect(detectGithubHostFlavor("github.acme.com")).toBe("ghe_server");
  });
});

describe(providerFromHost, () => {
  test("maps github.com to the github provider", () => {
    expect(providerFromHost("github.com")).toBe("github");
  });

  test("maps ghe.com hosts to ghe_cloud", () => {
    expect(providerFromHost("acme.ghe.com")).toBe("ghe_cloud");
  });

  test("maps self-hosted hosts to ghe_server", () => {
    expect(providerFromHost("github.acme.com")).toBe("ghe_server");
  });
});

describe(resolveGithubHostUrls, () => {
  test("resolves github.com urls", () => {
    expect(resolveGithubHostUrls({ host: "github.com" })).toStrictEqual({
      apiBaseUrl: "https://api.github.com",
      flavor: "github_com",
      host: "github.com",
      webBaseUrl: "https://github.com",
    });
  });

  test("resolves ghe_cloud urls", () => {
    expect(resolveGithubHostUrls({ host: "acme.ghe.com" })).toStrictEqual({
      apiBaseUrl: "https://api.acme.ghe.com",
      flavor: "ghe_cloud",
      host: "acme.ghe.com",
      webBaseUrl: "https://acme.ghe.com",
    });
  });

  test("resolves ghe_server urls and normalizes the host", () => {
    expect(resolveGithubHostUrls({ host: "GitHub.Acme.com" })).toStrictEqual({
      apiBaseUrl: "https://github.acme.com/api/v3",
      flavor: "ghe_server",
      host: "github.acme.com",
      webBaseUrl: "https://github.acme.com",
    });
  });

  test("honors an explicit flavor override", () => {
    expect(
      resolveGithubHostUrls({ flavor: "ghe_cloud", host: "github.acme.com" }),
    ).toStrictEqual({
      apiBaseUrl: "https://api.github.acme.com",
      flavor: "ghe_cloud",
      host: "github.acme.com",
      webBaseUrl: "https://github.acme.com",
    });
  });
});
