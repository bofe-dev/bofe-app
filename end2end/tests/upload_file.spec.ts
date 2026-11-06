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
});
