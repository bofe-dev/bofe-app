import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";
import { faker } from "@faker-js/faker/locale/en";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.describe("file node page when user is authenticated", () => {
    test.use(sessionTestOptions());

    test("should display file node when ID is valid", async ({ page }) => {
        const id = faker.string.uuid();
        await page.goto(`/f/${id}`);

        await waitForSplash(page);

        await expect(
            page.locator(".breadcrumbs-item").filter({ hasText: "Home" }),
        ).toBeVisible();
        expect(
            await page
                .locator(".breadcrumbs-item")
                .filter({ visible: true })
                .count(),
        ).toBeGreaterThan(1);
    });
});

test.describe("file node page when user is unauthenticated", () => {
    test("should redirect to login", async ({ page }) => {
        const id = faker.string.uuid();
        await page.goto(`/f/${id}`);

        await waitForSplash(page);

        await expect(page).toHaveURL(/login/);
    });
});
