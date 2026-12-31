import { expect, test, type Page } from "@playwright/test";
import { faker } from "@faker-js/faker/locale/en";
import { initGraphQLHandler, sessionTestOptions, waitForSplash } from "./utils";

const APPLET_ORIGIN = "http://localhost:9090";
const PAGE_ORIGIN = "http://localhost:8080";

const appletHtml = `<!DOCTYPE html>
<html>
<body>
    <button id="save">Save</button>
    <button id="save-as">Save as</button>
    <button id="save-without-file-name">Save as without name</button>
    <script>
        const send = (payload) => window.parent.postMessage(JSON.stringify(payload), "${PAGE_ORIGIN}");

        document.getElementById("save").addEventListener("click", () => {
            send({ type: "Save", content: btoa("saved content") });
        });

        document.getElementById("save-as").addEventListener("click", () => {
            send({
                type: "SaveAs",
                content: btoa("saved copy"),
                file_name: "  notes.md  ",
                file_type: "  text/markdown  ",
            });
        });

        document.getElementById("save-without-file-name").addEventListener("click", () => {
            send({ type: "SaveAs", content: btoa("missing name"), file_type: "text/plain" });
        });
    </script>
</body>
</html>`;

test.beforeEach(async ({ page }) => {
    await initGraphQLHandler(page);
});

test.use(sessionTestOptions());

function makeFileNode(overrides: Record<string, unknown> = {}) {
    return {
        id: faker.string.uuid(),
        name: "notes.txt",
        extension: "txt",
        visibility: "PRIVATE",
        isFile: true,
        isFolder: false,
        thumbnailUrl: null,
        url: "https://example.com/notes.txt",
        blobFileType: "TEXT_PLAIN",
        blobKind: "TEXT",
        parent: null,
        favorite: null,
        ...overrides,
    };
}

async function initAppletRoutes(page: Page) {
    await page.route(/^http:\/\/localhost:9090\//, async (route) => {
        const url = new URL(route.request().url());

        if (url.pathname === "/index.json") {
            await route.fulfill({
                status: 200,
                headers: {
                    "Access-Control-Allow-Origin": "*",
                    "Content-Type": "application/json",
                },
                body: JSON.stringify({
                    version: "1",
                    list: [
                        {
                            name: "Test Applet",
                            path: "/test-applet",
                            supported_files: [
                                {
                                    name: "Text",
                                    kind: "text",
                                    file_type: "text/plain",
                                    extensions: ["txt", "*"],
                                    can_create: true,
                                },
                            ],
                        },
                    ],
                }),
            });
            return;
        }

        if (url.pathname === "/test-applet") {
            await route.fulfill({
                status: 200,
                headers: { "Content-Type": "text/html" },
                body: appletHtml,
            });
            return;
        }

        await route.fulfill({ status: 404 });
    });
}

test("should save applet content and refresh the file node", async ({ page, browserName }) => {
    const fileNode = makeFileNode();
    let fileNodeQueryCount = 0;
    const multipartRequests: { operation: { query: string; variables: Record<string, unknown> }; body: string }[] = [];

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNode: () => {
                    fileNodeQueryCount += 1;
                    return fileNode;
                },
            },
            FileNodeObject: {
                blobFileType: () => "TEXT_PLAIN",
                blobKind: () => "TEXT",
            },
        }),
        multipart: (operation, body) => {
            multipartRequests.push({ operation, body });
            return { data: { updateFileContent: { id: fileNode.id } } };
        },
    });
    await initAppletRoutes(page);

    await page.goto(`/f/${fileNode.id}`);
    await waitForSplash(page);

    const iframe = page.locator("iframe.file-viewer-applet");
    await expect(iframe).toBeVisible();
    const initialFileNodeQueryCount = fileNodeQueryCount;

    await page.frameLocator("iframe.file-viewer-applet").locator("#save").click();

    await expect(page.getByText("File saved successfully")).toBeVisible();
    await expect.poll(() => fileNodeQueryCount).toBeGreaterThan(initialFileNodeQueryCount);
    expect(multipartRequests).toHaveLength(1);
    expect(multipartRequests[0].operation.query).toContain("updateFileContent");
    expect(multipartRequests[0].operation.variables.id).toBe(fileNode.id);
    expect(multipartRequests[0].body).toContain('filename="notes.txt"');

    // Playwright WebKit omits multipart file bytes when intercepting FormData requests.
    if (browserName !== "webkit") {
        expect(multipartRequests[0].body).toContain("saved content");
    }
});

test("should save applet content as a new file with trimmed metadata and open it", async ({ page }) => {
    const fileNode = makeFileNode();
    const savedFileNode = makeFileNode({
        name: "notes.md",
        extension: "md",
        url: "https://example.com/notes.md",
    });
    const requestedFileNodeIds: string[] = [];
    const multipartRequests: { operation: { query: string; variables: Record<string, unknown> }; body: string }[] = [];

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNode: (_root: unknown, variables: { id: string }) => {
                    requestedFileNodeIds.push(variables.id);
                    return variables.id === savedFileNode.id ? savedFileNode : fileNode;
                },
            },
            FileNodeObject: {
                blobFileType: () => "TEXT_PLAIN",
                blobKind: () => "TEXT",
            },
        }),
        multipart: (operation, body) => {
            multipartRequests.push({ operation, body });
            return { data: { uploadFile: { id: savedFileNode.id } } };
        },
    });
    await initAppletRoutes(page);

    await page.goto(`/f/${fileNode.id}`);
    await waitForSplash(page);

    await expect(page.locator("iframe.file-viewer-applet")).toBeVisible();
    await page.frameLocator("iframe.file-viewer-applet").locator("#save-as").click();

    await expect(page.getByText("File saved as a copy successfully")).toBeVisible();
    await expect(page).toHaveURL(`/f/${savedFileNode.id}`);
    await expect.poll(() => requestedFileNodeIds).toContain(savedFileNode.id);
    expect(multipartRequests).toHaveLength(1);
    expect(multipartRequests[0].operation.query).toContain("uploadFile");
    expect(multipartRequests[0].body).toContain('filename="notes.md"');
    expect(multipartRequests[0].body).toContain("Content-Type: text/markdown");
});

test("should show an error when saving the applet fails", async ({ page }) => {
    const fileNode = makeFileNode();
    let fileNodeQueryCount = 0;

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNode: () => {
                    fileNodeQueryCount += 1;
                    return fileNode;
                },
            },
            FileNodeObject: {
                blobFileType: () => "TEXT_PLAIN",
                blobKind: () => "TEXT",
            },
        }),
        multipart: () => ({ errors: [{ message: "Could not save file" }] }),
    });
    await initAppletRoutes(page);

    await page.goto(`/f/${fileNode.id}`);
    await waitForSplash(page);

    await expect(page.locator("iframe.file-viewer-applet")).toBeVisible();
    const initialFileNodeQueryCount = fileNodeQueryCount;
    await page.frameLocator("iframe.file-viewer-applet").locator("#save").click();

    await expect(page.getByText("Could not save file")).toBeVisible();
    await expect(page.getByText("File saved successfully")).toHaveCount(0);
    expect(fileNodeQueryCount).toBe(initialFileNodeQueryCount);
});

test("should show an error when SaveAs is missing a file name", async ({ page }) => {
    const fileNode = makeFileNode();
    let multipartRequestCount = 0;

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNode: () => fileNode,
            },
            FileNodeObject: {
                blobFileType: () => "TEXT_PLAIN",
                blobKind: () => "TEXT",
            },
        }),
        multipart: () => {
            multipartRequestCount += 1;
            return { data: { uploadFile: { id: faker.string.uuid() } } };
        },
    });
    await initAppletRoutes(page);

    await page.goto(`/f/${fileNode.id}`);
    await waitForSplash(page);

    await expect(page.locator("iframe.file-viewer-applet")).toBeVisible();
    await page.frameLocator("iframe.file-viewer-applet").locator("#save-without-file-name").click();

    await expect(page.getByText("A file name and file type are required for SaveAs")).toBeVisible();
    expect(multipartRequestCount).toBe(0);
});

test("should ignore applet save messages from a different origin", async ({ page }) => {
    const fileNode = makeFileNode();
    let multipartRequestCount = 0;

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                fileNode: () => fileNode,
            },
            FileNodeObject: {
                blobFileType: () => "TEXT_PLAIN",
                blobKind: () => "TEXT",
            },
        }),
        multipart: () => {
            multipartRequestCount += 1;
            return { data: { updateFileContent: { id: fileNode.id } } };
        },
    });
    await initAppletRoutes(page);

    await page.goto(`/f/${fileNode.id}`);
    await waitForSplash(page);

    await expect(page.locator("iframe.file-viewer-applet")).toBeVisible();
    await page.evaluate((origin) => {
        window.postMessage(JSON.stringify({ type: "Save", content: "c2F2ZWQ=" }), origin);
    }, APPLET_ORIGIN);
    await page.waitForTimeout(300);

    expect(multipartRequestCount).toBe(0);
    await expect(page.getByText("File saved successfully")).toHaveCount(0);
});

test("should not accept save messages on a read-only file page", async ({ page }) => {
    const fileNode = makeFileNode({ visibility: "PUBLIC" });
    let multipartRequestCount = 0;

    await initGraphQLHandler(page, {
        resolvers: () => ({
            QueryRoot: {
                userByUsername: () => ({
                    id: faker.string.uuid(),
                    username: "test",
                    initials: "TT",
                    avatarImageThumbnailUrl: null,
                    displayName: "Test User",
                    fileNode,
                }),
            },
            FileNodeObject: {
                blobFileType: () => "TEXT_PLAIN",
                blobKind: () => "TEXT",
            },
        }),
        multipart: () => {
            multipartRequestCount += 1;
            return { data: { updateFileContent: { id: fileNode.id } } };
        },
    });
    await initAppletRoutes(page);

    // Navigate client-side so the blocking public query is fetched in the browser where Playwright can mock it.
    await page.goto("/");
    await waitForSplash(page);
    await page.evaluate((path) => {
        window.history.pushState({}, "", path);
        window.dispatchEvent(new PopStateEvent("popstate"));
    }, `/u/test/f/${fileNode.id}`);

    const iframe = page.locator("iframe.file-viewer-applet");
    await expect(iframe).toBeVisible();
    await expect(iframe).toHaveAttribute("src", /read_only=true/);

    await page.frameLocator("iframe.file-viewer-applet").locator("#save").click();
    await page.waitForTimeout(300);

    expect(multipartRequestCount).toBe(0);
    await expect(page.getByText("File saved successfully")).toHaveCount(0);
});
