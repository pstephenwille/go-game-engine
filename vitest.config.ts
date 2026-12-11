import { playwright } from "@vitest/browser-playwright";
import { defineConfig } from "vitest/config";

const include = ["package-tests/**/*.test.ts"];

export default defineConfig({
  test: {
    projects: [
      { test: { name: "node", environment: "node", include } },
      {
        optimizeDeps: {
          include: ["@pstephenwille/go-game-engine"],
          force: true,
        },
        test: {
          name: "browser",
          include,
          browser: {
            enabled: true,
            headless: true,
            provider: playwright(),
            instances: [{ browser: "chromium" }],
          },
        },
      },
    ],
  },
});
