import { test, expect } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should be a link to change password page", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("link", { name: "Settings" }).click();
    await page.getByRole("link", { name: "Change password" }).click();

    await expect(page).toHaveURL("/settings/password");
});

test.describe("change password", () => {
    test("should update the password when all fields are valid", async ({ page }) => {
        await page.goto("/settings/password");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Change password" })).toBeVisible();

        await page.locator("#current_password").fill(faker.internet.password());
        await page.locator("#new_password").fill(faker.internet.password());
        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Password updated successfully")).toBeVisible();
    });

    test("should fail when all fields are empty", async ({ page }) => {
        await page.goto("/settings/password");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Change password" })).toBeVisible();

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Can't be blank").filter({ visible: true })).toHaveCount(2);
        await expect(page.getByText("Failed to submit form")).toBeVisible();
    });
});
