import { describeActionable } from "./actionable.js";
import { DEFAULT_PRIVACY_POLICY, resolvePrivacyPolicy } from "./privacy.js";
import { describe, expect, test } from "vitest";

describe(describeActionable, () => {
  test("omits missing and empty optional fields", () => {
    const element = document.createElement("button");

    element.setAttribute("name", "");

    element.setAttribute("aria-label", "");

    element.setAttribute("role", "");

    element.textContent = "   ";

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY)).toStrictEqual({
      tag: "button",
    });
  });

  test("extracts the supported DOM attributes without the target URL", () => {
    const element = document.createElement("a");

    element.id = "details";
    element.href = "/details?token=secret";

    element.setAttribute("name", "details-link");

    element.setAttribute("aria-label", "Read details");

    element.setAttribute("role", "link");

    element.dataset["custom"] = "not captured";

    element.textContent = "  Details  ";

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY)).toStrictEqual({
      tag: "a",
      id: "details",
      name: "details-link",
      ariaLabel: "Read details",
      role: "link",
      text: "Details",
    });
  });

  test("limits captured text to 120 characters", () => {
    const element = document.createElement("button");

    element.textContent = `  ${"x".repeat(121)}  `;

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY)).toStrictEqual({
      tag: "button",
      text: "x".repeat(120),
    });
  });
});

describe("email addresses in captured text", () => {
  test("redacts an email address that is the whole element text", () => {
    const element = document.createElement("button");

    element.textContent = "luke@interfere.com";

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY)).toStrictEqual({
      tag: "button",
      text: "[REDACTED]",
    });
  });

  test("redacts emails inside longer text and across nested elements, keeping the rest", () => {
    const element = document.createElement("a");

    element.append("Signed in as ");

    const strong = document.createElement("strong");

    strong.textContent = "first.last+tag@sub.example.co.uk";

    element.append(strong, " (switch)");

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY).text).toBe(
      "Signed in as [REDACTED] (switch)",
    );
  });

  test("redacts an email that straddles the 120 character limit", () => {
    const element = document.createElement("button");

    element.textContent = `${"x".repeat(110)} someone@example.com`;

    const { text } = describeActionable(element, DEFAULT_PRIVACY_POLICY);

    expect(text).not.toContain("someone");

    expect(text).not.toContain("@");
  });

  test("redacts emails in the aria-label and an explicit data-interfere-label", () => {
    const element = document.createElement("button");

    element.setAttribute("aria-label", "Account menu for a@b.io");

    element.dataset["interfereLabel"] = "Menu a@b.io";

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY)).toStrictEqual({
      tag: "button",
      ariaLabel: "Account menu for [REDACTED]",
      label: "Menu [REDACTED]",
    });
  });

  test("leaves text without an email address untouched", () => {
    const element = document.createElement("button");

    element.textContent = "Email us @ support, or call 5 pm @ home";

    expect(describeActionable(element, DEFAULT_PRIVACY_POLICY).text).toBe(
      "Email us @ support, or call 5 pm @ home",
    );
  });

  test("still omits text entirely under block and mask selectors", () => {
    const policy = resolvePrivacyPolicy({
      blockSelector: ".secret",
      maskTextSelector: ".quiet",
    });

    const blocked = document.createElement("button");

    blocked.className = "secret";

    blocked.textContent = "luke@interfere.com";

    expect(describeActionable(blocked, policy)).toStrictEqual({
      tag: "button",
      privacy: "blocked",
    });

    const masked = document.createElement("button");

    masked.className = "quiet";

    masked.textContent = "luke@interfere.com";

    expect(describeActionable(masked, policy)).toStrictEqual({
      tag: "button",
      privacy: "masked",
    });
  });
});
