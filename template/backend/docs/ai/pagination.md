# Note pagination

The engine contract, HMAC tokens, limits, and generic integration are documented in the [wernyx pagination guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md). [Shared configuration](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md) defines `CURSOR_HMAC_KEY`. These guides are canonical and ship with the crate.

## Application-specific contracts

The note listing defaults to limit 20 (1–100) and order `id desc`, with an ID tie-breaker in the same direction; `limit`, `after`, `sort`, and `direction` come from `wernyx::pagination::ListQuery`. Responses contain `items`, `next_cursor`, and `has_more`, without a total COUNT or OFFSET.

| Resource | Allowed sort fields | Filters |
|---|---|---|
| Notes | `id`, `title` | `title` (1–100 characters) and an internal owner from the authenticated user |

The specification lives in `src/modules/notes/domain/repository/pagination.rs`, declared with `wernyx::keyset!` (the sortable fields and their types; the sort, position, and `PaginationSpec` are generated). The text filter is a case-insensitive literal substring with outer whitespace trimmed and empty values treated as absent: `%` and `_` are not wildcards. Keyset comparison, ordering, and indexes use the same PostgreSQL collation.

UUIDv7 does not replace `created_at` or guarantee global transaction ordering. Pagination is not a snapshot: changes to sort fields between requests may move rows.

The owner is included in the signed context and every SQL query, without being an HTTP parameter: the filters are `Scoped<NoteFilters>`, which `wernyx_resource::crud::Crud::list` scopes with the authenticated owner, so a cursor of one account is rejected under another (`400 invalid_cursor`).

## SQL and validation

Concrete queries live in `sql/queries/`; they are selected with closed enums and exhaustive matches, never columns or SQL interpolated from input. Every `list_*` query follows one of the guide's two templates, according to the [solution selection table](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md#which-solution-to-use):

| Resource | Template | Reason |
|---|---|---|
| Notes | [Stable plans](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md#sql-with-stable-plans), `strpos` inside the CTE | The filter is owner-scoped by the `(user_id, id)` and `(user_id, title, id)` indexes |

A listing over a global table, where a rare term would scan the whole table, uses the [hybrid search template](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md#hybrid-search-template) with `pg_trgm` instead; the reference application shows it in its `list_users_*` queries ([its pagination](../../../.wernyx/wernyx-starter/reference/backend/docs/ai/pagination.md), in `.wernyx/wernyx-starter/reference/backend`). Cornucopia validates against the schema during generation; Cargo does not check whether a deployed database has the current schema. Do not edit generated code manually.

```sh
TEST_DATABASE_URL='postgres://...' cargo test postgres_notes -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test postgres_list_query_plans -- --ignored
```

`postgres_list_query_plans` visits **all** `--! list_*` queries in `sql/queries/` and checks their generic plans with data volume and statistics, using the relevant template rules (it recognizes hybrid queries by `:scan_budget`). It fails if a new query deviates from its template or a sort index is missing; queries do not need manual registration in the test.

`postgres_notes` checks orders, ties, the title filter, continuation, and owner isolation through HTTP against PostgreSQL. Use PostgreSQL 18 with permission to create temporary schemas. Each sort's indexes are declared in `sql/schema/schema.sql`; regenerate Cornucopia and apply them using [Database schema](database-schema.md). Cryptographic verification and page construction stay in the crates, not duplicated in this module.
