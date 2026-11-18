import { expect, test } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test("shows storage usage and links to the storage page", async ({ page }) => {
    await page.goto("/");
    await waitForSplash(page);

    const storageLink = page.locator('a[href="/storage"]');
    await expect(storageLink).toBeVisible();
    await expect(storageLink.locator(".tooltip-content progress")).toBeAttached();
    await expect(storageLink.locator(".tooltip-content")).toContainText(/used/);
    await expect(storageLink.locator(".tooltip-content")).toContainText(/total/);
    await storageLink.click();

    await expect(page).toHaveURL(/\/storage$/);
    await expect(page.getByRole("heading", { name: "Storage" })).toBeVisible();
    const storageCard = page.locator("section").first();
    await expect(storageCard.getByRole("progressbar")).toBeVisible();
    await expect(storageCard.getByText(/used/)).toBeVisible();
    await expect(storageCard.getByText(/total/)).toBeVisible();

    await expect(page.getByRole("heading", { name: "Upgrade subscription" })).toBeVisible();
    const totalSpaceInput = page.getByLabel("Total storage (GiB)");
    const upgradeButton = page.getByRole("button", { name: "Upgrade subscription" });
    await expect(upgradeButton).toBeDisabled();
    await totalSpaceInput.fill("2");
    await expect(upgradeButton).toBeEnabled();
});
