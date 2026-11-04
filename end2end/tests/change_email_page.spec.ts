import { test, expect } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should be a link to change email page", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("link", { name: "Settings" }).click();
    await page.getByRole("link", { name: "Change email" }).click();

    await expect(page).toHaveURL("/settings/email");
});

test.describe("change email", () => {
    test("should enable submit only when the email changes", async ({ page }) => {
        await page.goto("/settings/email");
        await waitForSplash(page);

        const emailField = page.locator("#email");
        await expect(emailField).toBeVisible();
        const currentEmail = await emailField.inputValue();
        const submitButton = page.getByRole("button", { name: "Submit" });

        await expect(submitButton).toBeDisabled();
        await emailField.fill(currentEmail);
        await expect(submitButton).toBeDisabled();

        await emailField.fill(faker.internet.email());
        await expect(submitButton).toBeEnabled();
    });

    test("should update the email after password confirmation", async ({ page }) => {
        await page.goto("/settings/email");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Change email" })).toBeVisible();
        await page.locator("#email").fill(faker.internet.email());
        await page.getByRole("button", { name: "Submit" }).click();

        const dialog = page.getByRole("dialog");
        await expect(dialog.getByRole("heading", { name: "Confirm with password" })).toBeVisible();
        await dialog.locator("#password").fill(faker.internet.password());
        await dialog.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Email updated successfully")).toBeVisible();
        await expect(dialog).toBeHidden();
    });

    test("should require a password to confirm the email change", async ({ page }) => {
        await page.goto("/settings/email");
        await waitForSplash(page);

        await page.locator("#email").fill(faker.internet.email());
        await page.getByRole("button", { name: "Submit" }).click();

        const dialog = page.getByRole("dialog");
        await expect(dialog.getByRole("heading", { name: "Confirm with password" })).toBeVisible();
        await dialog.getByRole("button", { name: "Submit" }).click();

        await expect(dialog.getByText("Can't be blank").filter({ visible: true })).toBeVisible();
        await expect(dialog.getByText("Failed to submit form")).toBeVisible();
    });
});
