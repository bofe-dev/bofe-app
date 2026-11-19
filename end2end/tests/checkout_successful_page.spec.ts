import { expect, test } from "@playwright/test";
import { initGraphQLHandler, waitForSplash } from "./utils";
import { faker } from "@faker-js/faker/locale/en";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("shows not found when checkout_id is missing or invalid", async ({ page }) => {
    for (const url of ["/checkout-successful/", "/checkout-successful/?checkout_id=invalid"]) {
        await page.goto(url);
        await waitForSplash(page);
        await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
    }
});
