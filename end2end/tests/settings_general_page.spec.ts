import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("should navigate to the general settings page from settings", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    await page.getByRole("button", { name: /@[\w.]+/ }).click();
    await page.getByRole("link", { name: "Settings" }).click();

    await expect(page).toHaveURL("/settings");
    await expect(page.locator("h1", { hasText: "General settings" })).toBeVisible();
    await expect(page.locator("h2", { hasText: "Appearance" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Light" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Dark" })).toBeVisible();
    await expect(page.getByRole("button", { name: "System" })).toBeVisible();
});

test("should switch the color mode", async ({ page }) => {
    await page.goto("/settings");
    await waitForSplash(page);

    const html = page.locator("html");
    const lightButton = page.getByRole("button", { name: "Light" });
    const darkButton = page.getByRole("button", { name: "Dark" });
    const systemButton = page.getByRole("button", { name: "System" });

    await expect(html).toHaveAttribute("data-theme", "light");
    await expect(systemButton).toHaveClass(/btn-active/);

    await lightButton.click();
    await expect(html).toHaveAttribute("data-theme", "light");
    await expect(lightButton).toHaveClass(/btn-active/);
    await expect(systemButton).not.toHaveClass(/btn-active/);
    await expect.poll(() => page.evaluate(() => localStorage.getItem("_bofe_theme"))).toBe("light");

    await darkButton.click();
    await expect(html).toHaveAttribute("data-theme", "dark");
    await expect(darkButton).toHaveClass(/btn-active/);
    await expect(lightButton).not.toHaveClass(/btn-active/);
    await expect.poll(() => page.evaluate(() => localStorage.getItem("_bofe_theme"))).toBe("dark");

    await systemButton.click();
    await expect(systemButton).toHaveClass(/btn-active/);
    await expect(html).toHaveAttribute("data-theme", "light");
    await expect.poll(() => page.evaluate(() => localStorage.getItem("_bofe_theme"))).toBe("auto");

    await page.emulateMedia({ colorScheme: "dark" });
    await expect(html).toHaveAttribute("data-theme", "dark");
});

test("should persist the selected color mode after reloading", async ({ page }) => {
    await page.goto("/settings");
    await waitForSplash(page);

    await page.getByRole("button", { name: "Dark" }).click();
    await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");

    await page.reload();
    await waitForSplash(page);

    await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
    await expect.poll(() => page.evaluate(() => localStorage.getItem("_bofe_theme"))).toBe("dark");
});
