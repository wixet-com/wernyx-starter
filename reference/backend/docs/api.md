# Using the API

[← README](../README.md) · [Create an account and obtain a JWT](quickstart.md#6-create-an-account-and-try-protected-routes) · [MCP](local-mcp.md)

## Routes and permissions

| Route | Access and behavior |
|---|---|
| `GET /health`, `GET /health/ready` | Public; orchestrator probes |
| `GET /openapi.json` | Public; JSON specification, no bundled Swagger UI |
| CRUD `/users` | Public, demonstration only; deleting a user with products returns `409 user_in_use` |
| `GET /me` | Protected; loads or provisions the local user |
| `GET /me/profile`, `PATCH /me/profile` | Protected; the user's profile (`bio`, `language`), created with the user; `404` if they have none |
| `GET /me/summary` | Protected; user and product count (`user`, `product_count`) |
| `DELETE /me` | Protected; deletes the user, their products and the products' variants (`204`) |
| `GET /products`, `POST /products`, `GET /products/{id}`, `PATCH /products/{id}`, `DELETE /products/{id}` | Protected and restricted to the authenticated owner; `PATCH` changes only the fields sent; deleting a product with variants returns `409 in_use` |
| `GET /products/{product_id}/variants`, `POST /products/{product_id}/variants` | Protected; lists or creates the variants (`name`, `price_cents`) of one of the authenticated owner's products; another user's product or a missing one returns `404` |
| `GET /variants/{id}`, `PATCH /variants/{id}`, `DELETE /variants/{id}` | Protected and restricted to the authenticated owner |
| `POST /products/{id}/duplicate` | Protected; copies one of the authenticated owner's products (`201`) |
| `GET /users/{id}/products` | Protected; only if the parent is the authenticated user |
| `POST /mcp` | OAuth-protected, audience `MCP_RESOURCE_URL`; `whoami`, `get_profile`, `list_products`, `get_product`, `list_variants` and `get_variant` (scope `mcp:read`), `update_profile`, `create_product`, `duplicate_product`, `update_product`, `delete_product`, `create_variant`, `update_variant` and `delete_variant` (also `mcp:write`) |
| `GET /.well-known/oauth-protected-resource[/mcp]` | Public; OAuth discovery for MCP |

**Do not deploy the public user CRUD without deciding on its access policy.** The base imposes no roles or ACLs; each application implements its business permissions. Use the stable error `code` values for programmatic handling, not the `message` text: each error response of `contract/openapi.json` lists its codes as an enum (`ApiErrorResponse_user_in_use`, `ApiErrorResponse_account_not_linked`…), and a `422 validation_error` keys its `errors` by field path, both for broken rules and for values of the wrong type.

## Identity and the local user

`CurrentUser<AppUser>` looks up the **issuer + subject** pair, never email. The external `sub` does not replace the local UUID.

A verified identity without a link is provisioned if it provides valid `name` and `email` claims: `first_name = name`, `last_name = ''`, and a PostgreSQL-generated UUIDv7. Concurrent requests obtain the same account. A new identity without enough profile data receives `403`; an existing linked identity can be loaded without those claims. Without a token, the response is `401`.

Existing profiles are not overwritten and provisioning does not copy roles. A signed email is not necessarily a verified email. Creating a row through the public CRUD does not link it to Better Auth.

**Deleting the local account does not revoke the external identity:** it can be provisioned again while still authenticated. Blocking and revocation policies belong to the application. Resolver and MCP details are in [Application authentication](ai/authentication.md).

## List users

With the API on port 3000:

```sh
curl 'http://localhost:3000/users?limit=20&sort=id&direction=desc'
curl 'http://localhost:3000/users?first_name=ana&sort=last_name&direction=asc'
```

`first_name` and `last_name` perform case-insensitive literal substring searches with at least 3 characters (`422` for shorter terms). They use hybrid search with `pg_trgm`; `%` and `_` are not wildcards.

## Authenticated user's products

With `ACCESS_TOKEN` from the quick start:

```sh
# Create: returns 201 and the product with its ID and owner.
curl -X POST http://localhost:3000/products \
  -H "Authorization: Bearer $ACCESS_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"name":"Keyboard","description":"Mechanical keyboard"}'

# List only your own products.
curl -H "Authorization: Bearer $ACCESS_TOKEN" \
  'http://localhost:3000/products?limit=20&sort=name&direction=asc&name=keyboard'

# Replace with the ID returned when creating the product.
curl -X DELETE 'http://localhost:3000/products/<product-id>' \
  -H "Authorization: Bearer $ACCESS_TOKEN"
```

Each product has `id`, `user_id`, `name`, and `description`. Ownership comes from the authenticated user: **`user_id` and `owner_id` are not accepted in the body or query**. Name and description are required; leading/trailing whitespace is trimmed and they allow 1–100 and 1–2000 characters respectively. The name is one line, without control characters; the description may span several lines: `\r\n` and `\r` are stored as `\n`, and tabs and other control characters are rejected (`422`, code `non_control_character`). The profile's `bio` follows the description's rule.

Lists support sorting by `id` or `name`, with `asc` or `desc`. Responses contain `items`, `next_cursor`, and `has_more`; continue with `after`, preserving filters and order. The cursor is bound to the user and cannot be reused under another account. The `name` filter is a case-insensitive literal substring search; `%` and `_` are not wildcards. See [Pagination](ai/pagination.md).

`POST /products/{id}/duplicate` creates a copy with the same name and description and returns it (`201`) with its own `id`.

Deleting your own product returns `204`; missing or other users' products return the same `404`. All operations enforce ownership in SQL. The FK uses `ON DELETE RESTRICT`: the public user CRUD cannot cascade-delete products.

### Nested collection

```sh
# Local UUID returned by GET /me, not the Better Auth sub.
export USER_ID='<your-local-user-uuid>'
curl -H "Authorization: Bearer $ACCESS_TOKEN" \
  "http://localhost:3000/users/$USER_ID/products?limit=20&sort=name&direction=asc"
```

The nested listing requires the parent to be the authenticated user; another UUID returns `404`, and unauthenticated access returns `401`. It reuses the DTO, use case, and pagination of the own-products listing; both URLs can share cursors for the same user, filters, and order. There are no nested POST/DELETE routes.

The code belongs to `src/modules/products/`, not users: the `Products` declaration lists it in `custom`, so `router::endpoints` serves the handler that `#[wernyx_resource::operation]` generates in `features/list_user_products.rs` (REST only, with the full path; `{id}` is its `id` argument), which calls the use case, and the use case checks the parent. See [Nested resources](ai/nested-resources.md).

## Delete the account

```sh
curl -X DELETE -H "Authorization: Bearer $ACCESS_TOKEN" http://localhost:3000/me
```

The `account` process module uses `users::api` and `products::api`, with no tables of its own. It deletes products first, then the user, using idempotent steps rather than a cross-module transaction. If it fails partway through (`500`, or `409 user_in_use` if a product was created between steps), repeating the request completes deletion.

A later request with a valid identity and profile can create another empty account: deletion is not revocation.

## Compatibility

`contract/openapi.json` is what frontends generate their clients from, and its `info.version` is the `version` of `Cargo.toml` (`wernyx::service_info!()`). `just contract-compat [base]` compares it with the contract at a git ref (`main` by default; in an application's CI, the target of the pull request or the previous head of the branch) using [oasdiff](https://github.com/oasdiff/oasdiff) in Docker:

- Additive changes pass: a new route, an optional request field, a new response field.
- Breaking changes fail: a removed route or response field, a new required request field, a stricter limit, a removed enum value, a field that stops accepting `null`, a new error `code` in a response (a client may switch over them). They pass only with a new major version in `Cargo.toml`, or minor while it is `0.x` (`0.1.0` → `0.2.0`), and the contract regenerated with it. The output lists them, to tell the frontends what to change.

A ref without `contract/openapi.json` has nothing to compare and passes.
