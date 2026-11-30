import { expect, test } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("should show not found when the file node cannot be loaded", async ({ page }) => {
    await page.goto(`/u/${faker.internet.username()}/f/${faker.string.uuid()}`);
    await waitForSplash(page);

    await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
});
