import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should close the About modal when Escape is pressed", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: "About" }).click();
    await expect(page.getByText(/Version:/)).toBeVisible();

    await page.keyboard.press("Escape");

    await expect(page.getByText(/Version:/)).not.toBeVisible();
});

test("should close the About modal when the browser back button is pressed", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: "About" }).click();
    await expect(page.getByText(/Version:/)).toBeVisible();

    await page.goBack();

    await expect(page.getByText(/Version:/)).not.toBeVisible();
    await expect(page).toHaveURL("/");
});

test("should keep a non-closable modal open when Escape is pressed", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("button", { name: "Logout" }).click();

    await expect(page.getByText("Are you sure you want to logout?")).toBeVisible();

    await page.keyboard.press("Escape");

    await expect(page.getByText("Are you sure you want to logout?")).toBeVisible();
});

test("should keep a non-closable modal open when the browser back button is pressed", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("button", { name: "Logout" }).click();

    await expect(page.getByText("Are you sure you want to logout?")).toBeVisible();

    await page.goBack();
    await page.goBack();

    await expect(page.getByText("Are you sure you want to logout?")).toBeVisible();
    await expect(page).toHaveURL("/");
});
