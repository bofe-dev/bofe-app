import { test, expect } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should link to the edit profile page from settings", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("link", { name: "Settings" }).click();

    await expect(page).toHaveURL("/settings");
    await expect(page.locator("h1", { hasText: "General settings" })).toBeVisible();

    await page.getByRole("link", { name: "Edit profile" }).click();

    await expect(page).toHaveURL("/settings/profile");
    await expect(page.locator("h1", { hasText: "Edit profile" })).toBeVisible();
});

test.describe("edit profile", () => {
    test("should require all profile fields", async ({ page }) => {
        await page.goto("/settings/profile");
        await waitForSplash(page);

        await page.locator("#full_name").fill("");
        await page.locator("#display_name").fill("");
        await page.locator("#birthdate").fill("");
        await page.locator("#language_code").selectOption("");
        await page.locator("#country_code").selectOption("");

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Can't be blank").filter({ visible: true })).toHaveCount(5);
        await expect(page.getByText("Failed to submit form")).toBeVisible();
    });

    test("should update the profile with valid fields", async ({ page }) => {
        await page.goto("/settings/profile");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Edit profile" })).toBeVisible();

        const fullName = faker.person.fullName();
        const displayName = faker.internet.username();
        const birthdate = "1990-01-01";
        const languageField = page.locator("#language_code");
        const countryField = page.locator("#country_code");

        await page.locator("#full_name").fill(fullName);
        await page.locator("#display_name").fill(displayName);
        await page.locator("#birthdate").fill(birthdate);
        await languageField.selectOption({ index: 1 });
        await countryField.selectOption({ index: 1 });

        await page.getByRole("button", { name: "Submit" }).click();
        await expect(page.getByText("Profile updated successfully")).toBeVisible();
    });
});
