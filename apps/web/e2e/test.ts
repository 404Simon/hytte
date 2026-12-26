import { AxeBuilder } from "@axe-core/playwright";
import { test as base, expect } from "@playwright/test";

import { newClient } from "./people";

export { expect };

const EXPECTED = /^Failed to load resource/;

async function settleAnimations() {
  const finite = document
    .getAnimations()
    .filter((animation) => animation.effect?.getComputedTiming().endTime !== Infinity);
  await Promise.allSettled(finite.map(({ finished }) => finished));
}

export const test = base.extend({
  page: async ({ page }, provide) => {
    const problems: string[] = [];
    page.on("pageerror", (error) => problems.push(String(error)));
    page.on("console", (message) => {
      if (message.type() === "error" && !EXPECTED.test(message.text())) {
        problems.push(message.text());
      }
    });
    await page.setExtraHTTPHeaders(newClient());
    await provide(page);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.evaluate(settleAnimations);
    const { violations } = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    problems.push(
      ...violations.flatMap(({ help, nodes }) => nodes.map(({ html }) => `${help}: ${html}`)),
    );
    expect(problems).toEqual([]);
  },
});
