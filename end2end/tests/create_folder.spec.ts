import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";
import { faker } from "@faker-js/faker/locale/en";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test.describe("Create Folder", () => {
    test("should create a folder when all fields are valid", async ({ page }) => {
        await page.goto("/");

        await waitForSplash(page);

        await expect(page.getByRole("menuitem", { name: "New Folder" })).toBeVisible();

        await page.getByRole("menuitem", { name: "New Folder" }).click();

        await expect(page.locator("h2", { hasText: "New Folder" })).toBeVisible();

        await page.locator("#name").fill(faker.word.sample());

        await page.locator("#visibility").selectOption("PRIVATE");

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Folder created successfully")).toBeVisible();

        await expect(page.getByRole("dialog", { name: "New Folder" })).toBeHidden();
    });

    test("should fail when all fields are empty", async ({ page }) => {
        await page.goto("/");

        await waitForSplash(page);

        await expect(page.getByRole("menuitem", { name: "New Folder" })).toBeVisible();

        await page.getByRole("menuitem", { name: "New Folder" }).click();

        await expect(page.locator("h2", { hasText: "New Folder" })).toBeVisible();

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Can't be blank").filter({ visible: true })).toHaveCount(2);

        await expect(page.getByText("Failed to submit form")).toBeVisible();
    });
});
