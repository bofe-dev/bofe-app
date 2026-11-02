import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should be a link to home page", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);
    await expect(page.locator("a", { hasText: "Bofe" })).toHaveAttribute(
        "href",
        "/",
    );
});
