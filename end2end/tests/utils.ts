import fs from "fs";
import path from "path";
import { createMockStore, addMocksToSchema } from "@graphql-tools/mock";
import { makeExecutableSchema } from "@graphql-tools/schema";
import { graphql } from "graphql";
import { faker } from "@faker-js/faker/locale/en";
import { Page } from "@playwright/test";

const graphQLSchemaString = fs.readFileSync(path.join(__dirname, "../../schema.graphql"), "utf-8");
const graphQLSchema = makeExecutableSchema({ typeDefs: graphQLSchemaString });
const graphQLMocks = {
    ByteSize: () => 10 * 1024 * 1024,
    DateTime: () => "2026-11-06T22:10:00.000Z",
    Money: () => "10.00 USD",
    NaiveDate: () => "2026-11-06",
};
const graphQLMockStore = createMockStore({
    schema: graphQLSchema,
    mocks: graphQLMocks,
});

const graphQLResolvers = (store) => ({
    MutationRoot: {
        confirmPasswordReset: () => true,
    },
    FileNodeObject: {
        isFile: (root) => !root.isFolder,
        url: (root) => (root.isFolder ? null : faker.image.url()),
        thumbnailUrl: (root) => (root.isFolder ? null : faker.image.url()),
        fileType: (root) => (root.isFolder ? null : "IMAGE_JPEG"),
    },
});

const graphQLSchemaWithMocks = addMocksToSchema({
    schema: graphQLSchema,
    store: graphQLMockStore,
    mocks: graphQLMocks,
    resolvers: graphQLResolvers,
});

export async function initGraphQLHandler(page: Page) {
    await page.route("**/graphql", async (route) => {
        const request = route.request();

        if (request.method() != "POST") {
            await route.continue();
            return;
        }

        const contentType = await request.headerValue("Content-Type");
        var result = null;

        if (contentType.includes("multipart/form-data")) {
            result = { data: { uploadFile: { id: faker.string.uuid() } } };
        } else {
            const body = request.postDataJSON();
            const headerAuth = await request.headerValue("Authorization");
            var currentUser = null;

            if (headerAuth != null && headerAuth.includes("Bearer ")) {
                currentUser = graphQLMockStore.get("UserObject", faker.string.uuid());
                currentUser.emailIsVerified = true;
            }

            graphQLMockStore.set("QueryRoot", "ROOT", "currentUser", currentUser);

            result = await graphql({
                schema: graphQLSchemaWithMocks,
                source: body.query,
                variableValues: body.variables,
            });
        }

        await route.fulfill({
            json: result,
        });
    });
}

export function sessionTestOptions() {
    return {
        storageState: {
            origins: [
                {
                    origin: "http://localhost:8080",
                    localStorage: [
                        {
                            name: "_bofe_session",
                            value: `{
                                "id": "d8880748-1f3d-4eb3-9d3a-295c88be08b3",
                                "token": "xxx",
                                "expiresAt": "2099-12-31T23:59:59.999Z",
                                "refreshedAt": null,
                                "createdAt": "2026-11-06T22:10:00.000Z"
                            }`,
                        },
                    ],
                },
            ],
        },
    };
}

export function mockUserByUsername(username: string) {
    const user = graphQLMockStore.get("UserObject", faker.string.uuid());
    user.username = username;
    graphQLMockStore.set("QueryRoot", "ROOT", "userByUsername", user);
}

export function mockUserByUsernameFileNode(username: string) {
    const user = graphQLMockStore.get("UserObject", faker.string.uuid());
    user.username = username;
    user.fileNode = {
        id: faker.string.uuid(),
        name: "Public folder",
        isFolder: true,
        isFile: false,
        visibility: "PUBLIC",
        parent: null,
    };
    user.fileNodes = [];
    graphQLMockStore.set("QueryRoot", "ROOT", "userByUsername", user);
}

export async function waitForSplash(page: Page) {
    await page.locator("#splash").waitFor({ state: "hidden" });
}
