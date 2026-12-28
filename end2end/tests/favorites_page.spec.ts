import { faker } from "@faker-js/faker/locale/en";
import { expect, test, type Page } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

test.use(sessionTestOptions());

function makeFileNode(overrides: Record<string, unknown> = {}) {
    return {
        id: faker.string.uuid(),
        name: faker.system.fileName(),
        extension: "txt",
        visibility: "PRIVATE",
        isFile: true,
        isFolder: false,
        thumbnailUrl: null,
        url: null,
        blobFileType: "TEXT_PLAIN",
        blobKind: "TEXT",
        parent: null,
        favorite: null,
        ...overrides,
    };
}

function fileNodeItem(page: Page, id: string) {
    return page.locator(".file-nodes-grid .file-node-item").filter({
        has: page.locator(`a[href="/f/${id}"]`),
    });
}

test("should show favorites without root file actions", async ({ page }) => {
    const favoriteId = faker.string.uuid();
    const fileNode = makeFileNode({
        favorite: {
            id: favoriteId,
        },
    });

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                favorites: () => [
                    {
                        id: favoriteId,
                        fileNode,
                    },
                ],
            },
        }),
    });

    await page.goto("/favorites");
    await waitForSplash(page);

    await expect(page.locator(".breadcrumbs-item").filter({ hasText: "Favorites" })).toBeVisible();
    await expect(fileNodeItem(page, fileNode.id)).toBeVisible();
    await expect(page.locator(".file-node-item").filter({ hasText: fileNode.name })).toBeVisible();
    await expect(page.getByRole("menuitem", { name: /New Folder|Upload Files/i })).toHaveCount(0);
});

test("should add a favorite and refresh the file node", async ({ page }) => {
    const fileNode = makeFileNode();
    const favoriteId = faker.string.uuid();
    let favorite: { id: string } | null = null;

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNodesConnection: () => ({
                    nodes: [{ ...fileNode, favorite }],
                    pageInfo: { hasNextPage: false, endCursor: null },
                }),
            },
            MutationRoot: {
                createFavorite: (_root: unknown, args: { fileNodeId: string }) => {
                    expect(args.fileNodeId).toBe(fileNode.id);
                    favorite = { id: favoriteId };
                    return favorite;
                },
            },
        }),
    });

    await page.goto("/");
    await waitForSplash(page);

    const item = fileNodeItem(page, fileNode.id);
    await expect(item).toBeVisible();
    await item.locator(".dropdown > button").click();
    await page.getByRole("button", { name: "Add to favorites", exact: true }).click();

    await expect(page.getByText("Added to favorites")).toBeVisible();
    await item.locator(".dropdown > button").click();
    await expect(page.getByRole("button", { name: "Remove from favorites", exact: true })).toBeVisible();
});

test("should show an error when adding a favorite fails", async ({ page }) => {
    const fileNode = makeFileNode();

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNodesConnection: () => ({
                    nodes: [fileNode],
                    pageInfo: { hasNextPage: false, endCursor: null },
                }),
            },
            MutationRoot: {
                createFavorite: () => {
                    throw new Error("Could not add favorite");
                },
            },
        }),
    });

    await page.goto("/");
    await waitForSplash(page);

    const item = fileNodeItem(page, fileNode.id);
    await expect(item).toBeVisible();
    await item.locator(".dropdown > button").click();
    await page.getByRole("button", { name: "Add to favorites", exact: true }).click();

    await expect(page.getByText("Could not add favorite")).toBeVisible();
    await expect(page.getByRole("button", { name: "Add to favorites", exact: true })).toBeVisible();
});

test("should remove a favorite and refresh the favorites page", async ({ page }) => {
    const favoriteId = faker.string.uuid();
    const fileNode = makeFileNode({
        favorite: {
            id: favoriteId,
        },
    });
    let favorites = [
        {
            id: favoriteId,
            fileNode,
        },
    ];

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                favorites: () => favorites,
            },
            MutationRoot: {
                deleteFavorite: (_root: unknown, args: { id: string }) => {
                    expect(args.id).toBe(favoriteId);
                    favorites = [];
                    return true;
                },
            },
        }),
    });

    await page.goto("/favorites");
    await waitForSplash(page);

    const item = fileNodeItem(page, fileNode.id);
    await expect(item).toBeVisible();
    await item.locator(".dropdown > button").click();
    await page.getByRole("button", { name: "Remove from favorites", exact: true }).click();

    await expect(page.getByText("Removed from favorites")).toBeVisible();
    await expect(item).toHaveCount(0);
});

test("should show an error when removing a favorite fails", async ({ page }) => {
    const favoriteId = faker.string.uuid();
    const fileNode = makeFileNode({
        favorite: {
            id: favoriteId,
        },
    });

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                favorites: () => [
                    {
                        id: favoriteId,
                        fileNode,
                    },
                ],
            },
            MutationRoot: {
                deleteFavorite: () => {
                    throw new Error("Could not remove favorite");
                },
            },
        }),
    });

    await page.goto("/favorites");
    await waitForSplash(page);

    const item = fileNodeItem(page, fileNode.id);
    await expect(item).toBeVisible();
    await item.locator(".dropdown > button").click();
    await page.getByRole("button", { name: "Remove from favorites", exact: true }).click();

    await expect(page.getByText("Could not remove favorite")).toBeVisible();
    await expect(item).toBeVisible();
});
