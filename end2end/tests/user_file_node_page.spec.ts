import { expect, test } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, mockUserByUsernameFileNode, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("should display a public user file node", async ({ page }) => {
    const username = faker.internet.username();
    const id = faker.string.uuid();
    mockUserByUsernameFileNode(username);

    await page.goto(`/u/${username}/f/${id}`);
    await waitForSplash(page);

    await expect(page.getByRole("link", { name: `@${username}` })).toBeVisible();
    await expect(page.getByRole("link", { name: "Public folder" })).toBeVisible();
});

test("should show not found when the file node cannot be loaded", async ({ page }) => {
    await page.route("**/graphql", async (route) => {
        await route.fulfill({
            json: {
                data: null,
                errors: [{ message: "Not found" }],
            },
        });
    });

    await page.goto(`/u/${faker.internet.username()}/f/${faker.string.uuid()}`);
    await waitForSplash(page);

    await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
});
