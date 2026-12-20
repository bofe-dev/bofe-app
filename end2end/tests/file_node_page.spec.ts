import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";
import { faker } from "@faker-js/faker/locale/en";

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.describe("file node page when user is authenticated", () => {
    test.use(sessionTestOptions());

    test("should display file node when ID is valid", async ({ page }) => {
        const id = faker.string.uuid();
        await page.goto(`/f/${id}`);

        await waitForSplash(page);

        await expect(
            page.locator(".breadcrumbs-item").filter({ hasText: "Home" }),
        ).toBeVisible();
        expect(
            await page
                .locator(".breadcrumbs-item")
                .filter({ visible: true })
                .count(),
        ).toBeGreaterThan(1);
    });

    test("should show and cancel the move bar", async ({ page }) => {
        await page.goto(`/f/${faker.string.uuid()}`);
        await waitForSplash(page);

        await page.locator(".file-node-menubar button.btn-square").click();
        await page.getByRole("button", { name: "Move", exact: true }).click();

        const moveBar = page.getByRole("alert");
        await expect(moveBar).toBeVisible();
        await moveBar.getByRole("button", { name: "Cancel" }).click();
        await expect(moveBar).toBeHidden();
    });

    test("should render an audio player for an audio file", async ({ page }) => {
        await initGraphQLHandler(page, {
            resolvers: () => ({
                FileNodeObject: {
                    blobFileType: () => "AUDIO_MP4",
                    blobKind: () => "AUDIO",
                    thumbnailUrl: () => null,
                },
            }),
        });
        await page.goto(`/f/${faker.string.uuid()}`);
        await waitForSplash(page);

        const audio = page.locator("audio.file-viewer-media");
        await expect(audio).toHaveCount(1);
        await expect(audio).toHaveAttribute("controls", "");
        await expect(audio).toHaveAttribute("src", /app_token=/);
    });
});

test.describe("file node page when user is unauthenticated", () => {
    test("should redirect to login", async ({ page }) => {
        const id = faker.string.uuid();
        await page.goto(`/f/${id}`);

        await waitForSplash(page);

        await expect(page).toHaveURL(/login/);
    });
});
