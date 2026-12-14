# User and product pagination

The engine contract, HMAC tokens, limits, and generic integration are documented in the [wernyx pagination guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md). [Shared configuration](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md) defines `CURSOR_HMAC_KEY`. These guides are canonical and ship with the crate.

## Application-specific contracts

Both modules default to limit 20 (1–100), order `id desc`, an ID tie-breaker in the same direction, and shared `PageQuery`. Responses contain `items`, `next_cursor`, and `has_more`, without a total COUNT or OFFSET.

| Resource | Allowed sort fields | Filters |
|---|---|---|
| Users | `id`, `first_name`, `last_name` | `first_name` and `last_name` (3–100 characters), AND between fields |
| Products | `id`, `name` | `name` and an internal owner from the authenticated user |

Specifications live in `src/modules/<resource>/domain/repository/pagination.rs`, declared with `wernyx::keyset!` (the sortable fields and their types; the sort, position, and `PaginationSpec` are generated). Text filters are case-insensitive literal substrings with outer whitespace trimmed and empty values treated as absent: `%` and `_` are not wildcards. Keyset comparison, ordering, and indexes use the same PostgreSQL collation.

Provisioned users may have empty last names; sorting and continuation treat them like any other value (the generated `position_matches` only checks the position variant, not its value). UUIDv7 does not replace `created_at` or guarantee global transaction ordering. Pagination is not a snapshot: changes to sort fields between requests may move rows.

The product owner is included in the signed context and every SQL query, without being an HTTP parameter. The `/users/{id}/products` alias authorizes the parent in the use case and shares the effective context of `/products`: cursors are interchangeable for the same account, filters, and order. Do not create a separate cursor format for the alias.

## SQL and validation

Concrete queries live in `sql/queries/`; they are selected with closed enums and exhaustive matches, never columns or SQL interpolated from input. Every `list_*` query follows one of the guide's two templates, according to the [solution selection table](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md#which-solution-to-use):

| Resource | Template | Reason |
|---|---|---|
| Products | [Stable plans](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md#sql-with-stable-plans), `strpos` inside the CTE | The filter is owner-scoped by the `(user_id, ...)` index |
| Users | [Hybrid search](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md#hybrid-search-template) with `pg_trgm` | Global table: a rare term would scan the entire table |

The user fallback uses `users_search_trgm_idx`, a trigram index on `first_name || ' ' || last_name`; `pg_trgm` is declared in `schema.sql`. The adapter builds patterns with `wernyx::database::contains_pattern` and passes `wernyx::pagination::SEARCH_SCAN_BUDGET`. Cornucopia validates against the schema during generation; Cargo does not check whether a deployed database has the current schema. Do not edit generated code manually.

```sh
TEST_DATABASE_URL='postgres://...' cargo test postgres_cursor -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test postgres_products -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test postgres_list_query_plans -- --ignored
```

`postgres_list_query_plans` visits **all** `--! list_*` queries in `sql/queries/` and checks their generic plans with data volume and statistics, using the relevant template rules (it recognizes hybrid queries by `:scan_budget`). It fails if a new query deviates from its template or a sort/trigram index is missing; queries do not need manual registration in the test.

`postgres_cursor` inserts more rows than the budget before a few matches, exercising the trigram fallback, and compares all variants and pages against a reference query. Tests need permission to create `pg_trgm` in the database (a trusted extension since PostgreSQL 13).

Use PostgreSQL 18 with permission to create temporary schemas; tests check orders, ties, filters, and owner isolation. Each sort's indexes are declared in `sql/schema/schema.sql`; regenerate Cornucopia and apply them using [Database schema](database-schema.md). Cryptographic verification and page construction stay in the crate, not duplicated in these modules.
