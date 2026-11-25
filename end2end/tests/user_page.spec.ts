import { expect, test } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, mockUserByUsername, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("should display the user profile for a username", async ({ page }) => {
    const username = faker.internet.username();

    mockUserByUsername(username);

    await page.goto(`/u/$username`);
    await waitForSplash(page);

    await expect(page.getByRole("link", { name: `@${username}` })).toBeVisible();
});

test("should show not found when the username cannot be loaded", async ({ page }) => {
    await page.route("**/graphql", async (route) => {
        await route.fulfill({
            json: {
                data: null,
                errors: [{ message: "Not found" }],
            },
        });
    });

    await page.goto(`/u/${faker.internet.username()}`);
    await waitForSplash(page);

    await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
});
