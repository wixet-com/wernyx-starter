# Using the API

[← README](../README.md) · [Create an account and obtain a JWT](quickstart.md#6-create-an-account-and-try-protected-routes) · [MCP](local-mcp.md)

## Routes and permissions

| Route | Access and behavior |
|---|---|
| `GET /health`, `GET /health/ready` | Public; orchestrator probes |
| `GET /openapi.json` | Public; JSON specification, no bundled Swagger UI |
| `GET /me` | Protected; loads or provisions the local user |
| `DELETE /me` | Protected; deletes the user and their notes (`204`) |
| `GET /notes`, `POST /notes`, `GET /notes/{id}`, `PATCH /notes/{id}`, `DELETE /notes/{id}` | Protected and restricted to the authenticated owner; `PATCH` changes only the fields sent |
| `POST /mcp` | OAuth-protected, audience `MCP_RESOURCE_URL`; `whoami`, `list_notes` and `get_note` (scope `mcp:read`), `create_note`, `update_note` and `delete_note` (also `mcp:write`) |
| `GET /.well-known/oauth-protected-resource[/mcp]` | Public; OAuth discovery for MCP |

Every application operation needs a user; only the core's probes, specification, and OAuth discovery are public. The base imposes no roles or ACLs; each application implements its business permissions. Use the stable error `code` values for programmatic handling, not the `message` text: each error response of `contract/openapi.json` lists its codes as an enum (`ApiErrorResponse_user_in_use`, `ApiErrorResponse_account_not_linked`…), and a `422 validation_error` keys its `errors` by field path, both for broken rules and for values of the wrong type.

## Identity and the local user

`CurrentUser<AppUser>` looks up the **issuer + subject** pair, never email. The external `sub` does not replace the local UUID.

A verified identity without a link is provisioned if it provides valid `name` and `email` claims: `first_name = name`, `last_name = ''`, and a PostgreSQL-generated UUIDv7. Concurrent requests obtain the same account. A new identity without enough profile data receives `403`; an existing linked identity can be loaded without those claims. Without a token, the response is `401`.

Existing users' names and email are not overwritten and provisioning does not copy roles. A signed email is not necessarily a verified email.

**Deleting the local account does not revoke the external identity:** it can be provisioned again while still authenticated. Blocking and revocation policies belong to the application. Resolver and MCP details are in [Application authentication](ai/authentication.md).

## Authenticated user's notes

With `ACCESS_TOKEN` from the quick start:

```sh
# Create: returns 201 and the note with its ID and owner.
curl -X POST http://localhost:3000/notes \
  -H "Authorization: Bearer $ACCESS_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Groceries","body":"Milk"}'

# List only your own notes.
curl -H "Authorization: Bearer $ACCESS_TOKEN" \
  'http://localhost:3000/notes?limit=20&sort=title&direction=asc&title=groc'

# Change only the body; replace with the ID returned when creating the note.
curl -X PATCH 'http://localhost:3000/notes/<note-id>' \
  -H "Authorization: Bearer $ACCESS_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"body":"Milk\nBread"}'

curl -X DELETE 'http://localhost:3000/notes/<note-id>' \
  -H "Authorization: Bearer $ACCESS_TOKEN"
```

Each note has `id`, `user_id`, `title`, and `body`. Ownership comes from the authenticated user: **`user_id` and `owner_id` are not accepted in the body or query**. Title and body are required on creation; leading/trailing whitespace is trimmed and they allow 1–100 and 1–2000 characters respectively. The title is one line, without control characters; the body may span several lines: `\r\n` and `\r` are stored as `\n`, and tabs and other control characters are rejected (`422`, code `non_control_character`).

Lists support sorting by `id` or `title`, with `asc` or `desc`. Responses contain `items`, `next_cursor`, and `has_more`; continue with `after`, preserving filters and order. The cursor is bound to the user and cannot be reused under another account. The `title` filter is a case-insensitive literal substring search; `%` and `_` are not wildcards. See [Pagination](ai/pagination.md).

Deleting your own note returns `204`; missing or other users' notes return the same `404`. All operations enforce ownership in SQL.

The notes are the plain CRUD that `wernyx_resource::resource!` generates. Operations with rules of their own, nested collections, and one-per-user resources are shown in the reference application, [`.wernyx/wernyx-starter/reference/backend`](../../.wernyx/wernyx-starter/reference/backend/docs/api.md) (`src/modules/products/features/duplicate_product.rs`, `variants.rs`, and `src/modules/users/features/profile.rs`).

## Delete the account

```sh
curl -X DELETE -H "Authorization: Bearer $ACCESS_TOKEN" http://localhost:3000/me
```

The `account` process module uses `users::api` and the data of each module (`users::api::OwnedData`, implemented by `notes`), with no tables of its own. It deletes notes first, then the user, using idempotent steps rather than a cross-module transaction. The notes' foreign key uses `ON DELETE RESTRICT`, so a user with notes is never deleted. If deletion fails partway through (`500`, or `409 user_in_use` if a note was created between steps), repeating the request completes it.

A later request with a valid identity and profile can create another empty account: deletion is not revocation.

## Compatibility

`contract/openapi.json` is what frontends generate their clients from, and its `info.version` is the `version` of `Cargo.toml` (`wernyx::service_info!()`). `just contract-compat [base]` compares it with the contract at a git ref (`main` by default; in CI, the target of the pull request or the previous head of the branch) using [oasdiff](https://github.com/oasdiff/oasdiff) in Docker:

- Additive changes pass: a new route, an optional request field, a new response field.
- Breaking changes fail: a removed route or response field, a new required request field, a stricter limit, a removed enum value, a field that stops accepting `null`, a new error `code` in a response (a client may switch over them). They pass only with a new major version in `Cargo.toml`, or minor while it is `0.x` (`0.1.0` → `0.2.0`), and the contract regenerated with it. The output lists them, to tell the frontends what to change.

A ref without `contract/openapi.json` has nothing to compare and passes.
