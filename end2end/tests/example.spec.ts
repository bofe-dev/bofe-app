import { test, expect } from "@playwright/test";

test("homepage has title and heading text", async ({ page }) => {
    await page.goto("/");

    await expect(page).toHaveTitle(/^Home | Bofe/);

    await expect(page.locator("h1")).toHaveText("Home");
});
