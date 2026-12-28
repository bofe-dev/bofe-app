import { faker } from "@faker-js/faker/locale/en";
import { test, expect, type Page } from "@playwright/test";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

async function mockFileManagerGraphQL(page: Page) {
    const folderId = faker.string.uuid();
    const nestedFolderId = faker.string.uuid();
    const fileId = faker.string.uuid();
    const folderName = faker.word.noun();
    const nestedFolderName = faker.word.noun();
    const fileName = faker.system.fileName();

    const parent = {
        id: folderId,
        name: folderName,
        visibility: "PRIVATE",
        parent: null,
    };

    const folder = {
        id: folderId,
        name: folderName,
        extension: null,
        visibility: "PRIVATE",
        isFile: false,
        isFolder: true,
        thumbnailUrl: null,
        url: null,
        blobFileType: null,
        blobKind: null,
        parent: null,
    };

    const nestedFolder = {
        id: nestedFolderId,
        name: nestedFolderName,
        extension: null,
        visibility: "PRIVATE",
        isFile: false,
        isFolder: true,
        thumbnailUrl: null,
        url: null,
        blobFileType: null,
        blobKind: null,
        parent,
    };

    const file = {
        id: fileId,
        name: fileName,
        extension: "jpg",
        visibility: "PRIVATE",
        isFile: true,
        isFolder: false,
        thumbnailUrl: null,
        url: null,
        blobFileType: "IMAGE_JPEG",
        blobKind: "IMAGE",
        parent,
    };

    const fileNodesById: Record<string, unknown> = {
        [folderId]: folder,
        [nestedFolderId]: nestedFolder,
        [fileId]: file,
    };
    const trashedFileNodeIds = new Set<string>();

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNode: (_root: unknown, args: { id: string }) => fileNodesById[args.id] ?? null,
                fileNodesConnection: (_root: unknown, args: { parentId?: string }) => {
                    if (args.parentId == null) {
                        return {
                            nodes: [folder],
                            pageInfo: { hasNextPage: false, endCursor: null },
                        };
                    }
                    if (args.parentId === folderId) {
                        return {
                            nodes: [nestedFolder, file].filter((fileNode) => !trashedFileNodeIds.has(fileNode.id)),
                            pageInfo: { hasNextPage: false, endCursor: null },
                        };
                    }
                    return {
                        nodes: [],
                        pageInfo: { hasNextPage: false, endCursor: null },
                    };
                },
            },
            MutationRoot: {
                updateFileNode: (_root: unknown, args: { id: string }) => ({ id: args.id }),
                moveFileNodeToTrash: (_root: unknown, args: { id: string }) => {
                    trashedFileNodeIds.add(args.id);
                    return { id: args.id };
                },
            },
        }),
    });

    return { folderId, nestedFolderId, fileId };
}

type FileManagerFixture = Awaited<ReturnType<typeof mockFileManagerGraphQL>>;

function fileNodeItemById(page: Page, id: string) {
    return page.locator(".file-nodes-grid .file-node-item").filter({
        has: page.locator(`a[href="/f/${id}"]`),
    });
}

async function openFolderWithMockedFiles(page: Page, fixture: FileManagerFixture) {
    await page.goto("/");
    await waitForSplash(page);
    await page.locator(`.file-node-item a[href="/f/${fixture.folderId}"]`).click();
    await expect(page).toHaveURL(`/f/${fixture.folderId}`);
    await expect(fileNodeItemById(page, fixture.nestedFolderId)).toBeVisible();
    await expect(fileNodeItemById(page, fixture.fileId)).toBeVisible();
}

async function openFileNodeMenu(page: Page, fileNodeId: string) {
    await fileNodeItemById(page, fileNodeId).locator(".dropdown > button").click();
}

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

    const modalHistoryState = () => page.evaluate(() => window.history.state);
    await expect.poll(modalHistoryState).toBe("modal_open");

    await page.goBack();
    await expect.poll(modalHistoryState).toBe("modal_open");
    await page.goBack();
    await expect.poll(modalHistoryState).toBe("modal_open");

    await expect(page.getByText("Are you sure you want to logout?")).toBeVisible();
    await expect(page).toHaveURL("/");
});

test.describe("file manager modals", () => {
    test("should stay on the folder when closing the context-menu edit modal", async ({ page }) => {
        const fixture = await mockFileManagerGraphQL(page);
        await openFolderWithMockedFiles(page, fixture);

        await openFileNodeMenu(page, fixture.fileId);
        await page.getByRole("button", { name: "Edit", exact: true }).click();
        await expect(page.locator("dialog.modal-open input#name")).toBeVisible();

        await page.locator("dialog.modal-open button.modal-close").click();

        await expect(page.locator("dialog.modal-open")).toHaveCount(0);
        await expect(page).toHaveURL(`/f/${fixture.folderId}`);
    });

    test("should stay on the folder after successfully editing a file node", async ({ page }) => {
        const fixture = await mockFileManagerGraphQL(page);
        await openFolderWithMockedFiles(page, fixture);

        await openFileNodeMenu(page, fixture.fileId);
        await page.getByRole("button", { name: "Edit", exact: true }).click();
        await page.locator("dialog.modal-open input#name").fill(faker.word.noun());
        await page.locator("dialog.modal-open form button[type=submit]").click();

        await expect(page.locator("dialog.modal-open")).toHaveCount(0);
        await expect(page).toHaveURL(`/f/${fixture.folderId}`);
    });

    test("should stay on the folder when canceling move-to-trash confirmation", async ({ page }) => {
        const fixture = await mockFileManagerGraphQL(page);
        await openFolderWithMockedFiles(page, fixture);

        await openFileNodeMenu(page, fixture.fileId);
        await page.getByRole("button", { name: "Move to trash", exact: true }).click();
        await expect(page.getByText("Are you sure you want to move this file node to the trash?")).toBeVisible();

        await page.locator("dialog.modal-open").getByRole("button", { name: "Cancel", exact: true }).click();

        await expect(page.locator("dialog.modal-open")).toHaveCount(0);
        await expect(page).toHaveURL(`/f/${fixture.folderId}`);
    });

    test("should remove the file and stay on the folder after confirming move to trash", async ({ page }) => {
        const fixture = await mockFileManagerGraphQL(page);
        await openFolderWithMockedFiles(page, fixture);

        await openFileNodeMenu(page, fixture.fileId);
        await page.getByRole("button", { name: "Move to trash", exact: true }).click();
        await expect(page.getByText("Are you sure you want to move this file node to the trash?")).toBeVisible();

        await page.locator("dialog.modal-open").getByRole("button", { name: "Accept", exact: true }).click();

        await expect(page.locator("dialog.modal-open")).toHaveCount(0);
        await expect(page).toHaveURL(`/f/${fixture.folderId}`);
        await expect(fileNodeItemById(page, fixture.fileId)).toHaveCount(0);
        await expect(page.getByText("Moved to trash successfully")).toBeVisible();
    });

    test("should navigate to the parent folder after trashing the current folder", async ({ page }) => {
        const fixture = await mockFileManagerGraphQL(page);
        await openFolderWithMockedFiles(page, fixture);

        await page.locator(`.file-nodes-grid a[href="/f/${fixture.nestedFolderId}"]`).click();
        await expect(page).toHaveURL(`/f/${fixture.nestedFolderId}`);

        await page.locator(".menubar .dropdown > button").click();
        await page.getByRole("button", { name: "Move to trash", exact: true }).click();
        await page.locator("dialog.modal-open").getByRole("button", { name: "Accept", exact: true }).click();

        await expect(page).toHaveURL(`/f/${fixture.folderId}`);
        await expect(page.locator("dialog.modal-open")).toHaveCount(0);
    });
});
