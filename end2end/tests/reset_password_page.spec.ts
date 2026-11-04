import { test, expect } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("should be a link to reset password page", async ({ page }) => {
    await page.goto("/login");
    await waitForSplash(page);

    await expect(page.getByRole("link", { name: "I forgot my password" })).toHaveAttribute(
        "href",
        "/reset-password",
    );

    await page.getByRole("link", { name: "I forgot my password" }).click();
    await expect(page).toHaveURL("/reset-password");
});

test.describe("reset password", () => {
    test("should require a username or email", async ({ page }) => {
        await page.goto("/reset-password");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Reset password" })).toBeVisible();
        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Can't be blank").filter({ visible: true })).toBeVisible();
        await expect(page.getByText("Failed to submit form")).toBeVisible();
    });

    test("should confirm the password reset with a code", async ({ page }) => {
        await page.goto("/reset-password");
        await waitForSplash(page);

        await page.locator("#username_or_email").fill(faker.internet.email());
        await page.getByRole("button", { name: "Submit" }).click();

        const dialog = page.locator("dialog");
        await expect(dialog.getByRole("heading", { name: "Confirm password reset" })).toBeVisible();
        await expect(page.getByText("Password reset code sent")).toBeVisible();

        await dialog.getByRole("button", { name: "Submit" }).click();
        await expect(dialog.getByText("Can't be blank").filter({ visible: true })).toBeVisible();
        await expect(dialog.getByText("Failed to submit form")).toBeVisible();

        await dialog.locator("#code").fill(faker.string.numeric(6));
        await dialog.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Password reset confirmed successfully")).toBeVisible();
        await expect(dialog).toBeHidden();
    });
});
