import fs from "fs";
import path from "path";
import { createMockStore, addMocksToSchema } from "@graphql-tools/mock";
import { makeExecutableSchema } from "@graphql-tools/schema";
import { graphql } from "graphql";
import { faker } from "@faker-js/faker/locale/en";
import { Page } from "@playwright/test";

type GraphQLMockResolvers = (store: ReturnType<typeof createMockStore>) => Record<string, any>;

type MultipartGraphQLOperation = {
    query: string;
    variables: Record<string, any>;
};

type MultipartGraphQLResolver = (operation: MultipartGraphQLOperation, body: string) => unknown | Promise<unknown>;

const graphQLSchemaString = fs.readFileSync(path.join(__dirname, "../../schema.graphql"), "utf-8");
const graphQLSchema = makeExecutableSchema({ typeDefs: graphQLSchemaString });
const graphQLMocks = {
    ByteSize: () => 10 * 1024 * 1024,
    DateTime: () => "2026-11-06T22:10:00.000Z",
    Money: () => "10.00 USD",
    Date: () => "2026-11-06",
};
const graphQLMockStore = createMockStore({
    schema: graphQLSchema,
    mocks: graphQLMocks,
});

const graphQLResolvers: GraphQLMockResolvers = (store) => ({
    MutationRoot: {
        confirmPasswordReset: () => true,
    },
    FileNodeObject: {
        isFile: (root) => !root.isFolder,
        url: (root) => (root.isFolder ? null : faker.image.url()),
        thumbnailUrl: (root) => (root.isFolder ? null : faker.image.url()),
        blobFileType: (root) => (root.isFolder ? null : "IMAGE_JPEG"),
        blobKind: (root) => (root.isFolder ? null : "IMAGE"),
    },
});

const graphQLSchemaWithMocks = addMocksToSchema({
    schema: graphQLSchema,
    store: graphQLMockStore,
    mocks: graphQLMocks,
    resolvers: graphQLResolvers,
});

function createGraphQLMockSchema(overrides: GraphQLMockResolvers) {
    const store = createMockStore({ schema: graphQLSchema, mocks: graphQLMocks });
    const resolvers: GraphQLMockResolvers = (store) => {
        const merged: Record<string, any> = { ...graphQLResolvers(store) };

        for (const [typeName, typeResolvers] of Object.entries(overrides(store))) {
            merged[typeName] = { ...merged[typeName], ...typeResolvers };
        }

        return merged;
    };

    return {
        store,
        schema: addMocksToSchema({
            schema: graphQLSchema,
            store,
            mocks: graphQLMocks,
            resolvers,
        }),
    };
}

function parseMultipartGraphQLOperations(body: string): MultipartGraphQLOperation {
    const header = 'name="operations"';
    const headerIndex = body.indexOf(header);

    if (headerIndex === -1) {
        throw new Error("Multipart request is missing GraphQL operations");
    }

    const contentStart = body.indexOf("\r\n\r\n", headerIndex);
    const contentEnd = contentStart === -1 ? -1 : body.indexOf("\r\n--", contentStart + 4);

    if (contentStart === -1 || contentEnd === -1) {
        throw new Error("Could not parse multipart GraphQL operations");
    }

    return JSON.parse(body.slice(contentStart + 4, contentEnd));
}

export async function initGraphQLHandler(
    page: Page,
    options: { resolvers?: GraphQLMockResolvers; multipart?: MultipartGraphQLResolver } = {},
) {
    const { schema, store } = options.resolvers
        ? createGraphQLMockSchema(options.resolvers)
        : { schema: graphQLSchemaWithMocks, store: graphQLMockStore };

    await page.route("**/graphql", async (route) => {
        const request = route.request();

        if (request.method() != "POST") {
            await route.continue();
            return;
        }

        const contentType = await request.headerValue("Content-Type");
        var result = null;

        if (contentType.includes("multipart/form-data")) {
            const body = request.postDataBuffer()?.toString("utf8") ?? "";
            const operation = parseMultipartGraphQLOperations(body);

            if (options.multipart) {
                result = await options.multipart(operation, body);
            } else if (operation.query.includes("updateFileContent")) {
                result = { data: { updateFileContent: { id: operation.variables.id } } };
            } else {
                result = { data: { uploadFile: { id: faker.string.uuid() } } };
            }
        } else {
            const body = request.postDataJSON();
            const headerAuth = await request.headerValue("Authorization");
            var currentUser = null;

            if (headerAuth != null && headerAuth.includes("Bearer ")) {
                currentUser = store.get("UserObject", faker.string.uuid());
                currentUser.emailIsVerified = true;
            }

            store.set("QueryRoot", "ROOT", "currentUser", currentUser);

            result = await graphql({
                schema,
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

export async function waitForSplash(page: Page) {
    await page.locator("#splash").waitFor({ state: "hidden" });
}
