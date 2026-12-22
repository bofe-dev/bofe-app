import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";
import path from "path";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

test.describe("Upload file", () => {
    test("should upload a file when is valid", async ({ page }) => {
        await page.goto("/");

        await waitForSplash(page);

        await expect(
            page.getByRole("menuitem", { name: "Upload files" }),
        ).toBeVisible();

        const fileChooserPromise = page.waitForEvent("filechooser");

        await page
            .getByRole("menuitem", { name: "Upload files" })
            .click({ force: true });

        const fileChooser = await fileChooserPromise;

        await fileChooser.setFiles(
            path.join(__dirname, "../../public/favicon.png"),
        );

        await expect(
            page.locator("h2", { hasText: "Uploading files" }),
        ).toBeVisible();
    });

    test("should upload multiple files when valid", async ({ page }) => {
        await page.goto("/");
        await waitForSplash(page);

        await expect(
            page.getByRole("menuitem", { name: "Upload files" }),
        ).toBeVisible();

        const fileChooserPromise = page.waitForEvent("filechooser");

        await page
            .getByRole("menuitem", { name: "Upload files" })
            .click({ force: true });

        const fileChooser = await fileChooserPromise;

        await fileChooser.setFiles([
            path.join(__dirname, "../../public/favicon.png"),
            path.join(__dirname, "../../public/icons/icon-192.png"),
        ]);

        await expect(
            page.locator("h2", { hasText: "Uploading files" }),
        ).toBeVisible();

        const cards = page.locator(".modal-box .card");

        await expect(cards).toHaveCount(2);
        await expect(cards.filter({ hasText: "favicon.png" })).toBeVisible();
        await expect(cards.filter({ hasText: "icon-192.png" })).toBeVisible();

        await expect(
            cards.locator("svg path[d='M20 6 9 17l-5-5']"),
        ).toHaveCount(2);

        const closeButton = page.getByRole("button", { name: "Close" });
        await expect(closeButton).toBeEnabled();

        await closeButton.click();

        await expect(
            page.locator("h2", { hasText: "Uploading files" }),
        ).toBeHidden();
    });
});
