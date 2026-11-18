import { expect, test } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";
import { faker } from "@faker-js/faker/locale/en";

test.use(sessionTestOptions());

test("shows confirmation and a home link for a succeeded checkout", async ({ page }) => {
    await initGraphQLHandler(page);

    const checkoutId = faker.string.uuid();

    await page.goto(`/checkout-successful/?checkout_id=${checkoutId}`);
    await waitForSplash(page);

    await expect(page.getByRole("heading", { name: "Checkout successful" })).toBeVisible();

    const homeLink = page.getByRole("link", { name: "Go to home" });
    await expect(homeLink).toHaveAttribute("href", "/");
    await homeLink.click();

    await expect(page).toHaveURL("/");
});

test("shows not found for a checkout that has not succeeded", async ({ page }) => {
    await initGraphQLHandler(page);

    const checkoutId = faker.string.uuid();

    await page.goto(`/checkout-successful/?checkout_id=${checkoutId}`);
    await waitForSplash(page);

    await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Checkout successful" })).toHaveCount(0);
});

test("shows not found when checkout_id is missing or invalid", async ({ page }) => {
    await initGraphQLHandler(page);

    for (const url of ["/checkout-successful/", "/checkout-successful/?checkout_id=invalid"]) {
        await page.goto(url);
        await waitForSplash(page);
        await expect(page.getByRole("heading", { name: "Page not found" })).toBeVisible();
    }
});
