# Using the API

[← README](../README.md) · [Create an account and obtain a JWT](quickstart.md#6-create-an-account-and-try-protected-routes) · [MCP](local-mcp.md)

## Routes and permissions

| Route | Access and behavior |
|---|---|
| `GET /health`, `GET /health/ready` | Public; orchestrator probes |
| `GET /openapi.json` | Public; JSON specification, no bundled Swagger UI |
| CRUD `/users` | Public, demonstration only; deleting a user with products returns `409 user_in_use` |
| `GET /me` | Protected; loads or provisions the local user |
| `GET /me/summary` | Protected; user and product count (`user`, `product_count`) |
| `DELETE /me` | Protected; deletes the user and their products (`204`) |
| `GET /products`, `POST /products`, `DELETE /products/{id}` | Protected and restricted to the authenticated owner |
| `GET /users/{id}/products` | Protected; only if the parent is the authenticated user |
| `POST /mcp` | OAuth-protected; `whoami` tool, audience `MCP_RESOURCE_URL`, scope `mcp:read` |
| `GET /.well-known/oauth-protected-resource[/mcp]` | Public; OAuth discovery for MCP |

**Do not deploy the public user CRUD without deciding on its access policy.** The base imposes no roles or ACLs; each application implements its business permissions. Use the stable error `code` values for programmatic handling, not the `message` text.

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

Each product has `id`, `user_id`, `name`, and `description`. Ownership comes from the authenticated user: **`user_id` and `owner_id` are not accepted in the body or query**. Name and description are required; leading/trailing whitespace is trimmed and they allow 1–100 and 1–2000 characters respectively, without control characters.

Lists support sorting by `id` or `name`, with `asc` or `desc`. Responses contain `items`, `next_cursor`, and `has_more`; continue with `after`, preserving filters and order. The cursor is bound to the user and cannot be reused under another account. The `name` filter is a case-insensitive literal substring search; `%` and `_` are not wildcards. See [Pagination](ai/pagination.md).

Deleting your own product returns `204`; missing or other users' products return the same `404`. All operations enforce ownership in SQL. The FK uses `ON DELETE RESTRICT`: the public user CRUD cannot cascade-delete products.

### Nested collection

```sh
# Local UUID returned by GET /me, not the Better Auth sub.
export USER_ID='<your-local-user-uuid>'
curl -H "Authorization: Bearer $ACCESS_TOKEN" \
  "http://localhost:3000/users/$USER_ID/products?limit=20&sort=name&direction=asc"
```

The nested listing requires the parent to be the authenticated user; another UUID returns `404`, and unauthenticated access returns `401`. It reuses the DTO, use case, and pagination of the own-products listing; both URLs can share cursors for the same user, filters, and order. There are no nested POST/DELETE routes.

The code belongs to `src/modules/products/`, not users: `router.rs` registers `Router::nest`, `features/list_user_products.rs` calls the use case, and the use case checks the parent. See [Nested resources](ai/nested-resources.md).

## Delete the account

```sh
curl -X DELETE -H "Authorization: Bearer $ACCESS_TOKEN" http://localhost:3000/me
```

The `account` process module uses `users::api` and `products::api`, with no tables of its own. It deletes products first, then the user, using idempotent steps rather than a cross-module transaction. If it fails partway through (`500`, or `409 user_in_use` if a product was created between steps), repeating the request completes deletion.

A later request with a valid identity and profile can create another empty account: deletion is not revocation.
