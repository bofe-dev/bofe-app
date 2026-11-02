import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should be a logout button in the user menu", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await expect(page.getByRole("button", { name: "Logout" })).not.toBeVisible();

    await page.getByRole("button", { name: /@[\w.]+/ }).click();

    await expect(page.getByRole("button", { name: "Logout" })).toBeVisible();
});

test("should logout the user", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("button", { name: "Logout" }).click();

    await expect(page.getByText("Are you sure you want to logout?")).toBeVisible();

    await page.getByRole("button", { name: "Accept" }).click();

    await expect(page.getByText("Session finished")).toBeVisible();
    await expect(page.getByRole("button", { name: /@[\w.]+/ })).not.toBeVisible();
});
