import { test, expect } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test("should be a link to register page", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);
    await expect(page.getByRole("link", { name: "Register" })).toHaveAttribute("href", "/register");
});

test.describe("user register", () => {
    test("should register a new user when all fields are valid", async ({ page }) => {
        await page.goto("/register");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Register" })).toBeVisible();

        await page.locator("#username").fill(faker.internet.username());
        await page.locator("#email").fill(faker.internet.email());
        await page.locator("#password").fill(faker.internet.password());
        await page.locator("#full_name").fill(faker.person.fullName());
        await page.locator("#birthdate").fill(faker.date.birthdate().toISOString().split("T")[0]);
        await page.locator("#country_code").selectOption(faker.location.countryCode());

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("User created successfully")).toBeVisible();

        await expect(page).toHaveURL("/");
        await expect(page).toHaveTitle(/^Home \| Bofe( \(dev\))?$/);
        await expect(page.getByRole("button", { name: /@[\w.]+/ })).toBeVisible();
    });

    test("should fail when all fields are empty", async ({ page }) => {
        await page.goto("/register");
        await waitForSplash(page);

        await expect(page.locator("h1", { hasText: "Register" })).toBeVisible();

        await page.getByRole("button", { name: "Submit" }).click();

        await expect(page.getByText("Can't be blank").filter({ visible: true })).toHaveCount(6);

        await expect(page.getByText("Failed to submit form")).toBeVisible();
    });
});
