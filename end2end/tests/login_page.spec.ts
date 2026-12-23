import { test, expect } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("should be a link to login page", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);
    await expect(page.getByRole("link", { name: "login" })).toHaveAttribute("href", "/login");
});

test.describe("user login", () => {
    test("should login when all fields are valid", async ({ page }) => {
        await page.goto("/login");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Login" })).toBeVisible();

        await page.locator("#username_or_email").fill(faker.internet.username());
        await page.locator("#password").fill(faker.internet.password());

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Session started successfully")).toBeVisible();

        await expect(page).toHaveURL("/");
        await expect(page).toHaveTitle(/^Home \| Bofe( \(dev\))?$/);
        await expect(page.getByRole("button", { name: /@[\w.]+/ })).toBeVisible();
    });

    test("should fail when all fields are empty", async ({ page }) => {
        await page.goto("/login");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Login" })).toBeVisible();

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Can't be blank").filter({ visible: true })).toHaveCount(2);

        await expect(page.getByText("Failed to submit form")).toBeVisible();
    });
});
