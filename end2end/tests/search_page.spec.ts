import { faker } from "@faker-js/faker/locale/en";
import { test, expect } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.use(sessionTestOptions());

test("should search file nodes after the debounced query", async ({ page }) => {
    const fileNodeId = faker.string.uuid();
    const fileName = faker.system.fileName();

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                searchFileNodes: () => [
                    {
                        id: fileNodeId,
                        name: fileName,
                        visibility: "PRIVATE",
                        isFile: true,
                        isFolder: false,
                        thumbnailUrl: null,
                        blobFileType: "TEXT_PLAIN",
                        blobKind: "TEXT",
                        parent: null,
                    },
                ],
            },
        }),
    });

    await page.goto("/search");
    await waitForSplash(page);

    await page.getByPlaceholder("Search").fill("nebula");

    await expect(
        page.locator(`.file-node-item a[href="/f/${fileNodeId}"]`),
    ).toBeVisible();
    await expect(page.locator(".file-node-item").filter({ hasText: fileName })).toBeVisible();
});
