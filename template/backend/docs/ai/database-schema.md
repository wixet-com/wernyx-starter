# Database schema

This application **does not use migrations**. Its schema is declarative: `sql/schema/schema.sql` describes the complete desired state, and [pg-schema-diff](https://github.com/stripe/pg-schema-diff) computes and applies the statements needed to bring each database to that state. Do not create numbered migration files, `migrations/` directories, or `ALTER` scripts to apply changes.

`wernyx` neither applies nor checks the schema at startup; this convention belongs to the application.

## Single source of truth

| File | Consumers |
|---|---|
| `sql/schema/schema.sql` | pg-schema-diff (`--to-dir sql/schema`), Cornucopia (`cornucopia fresh`), and PostgreSQL tests (`include_str!`) |
| `sql/queries/*.sql` | Cornucopia, which generates `crates/database` |

Keep one plain-DDL schema file without `psql` meta-commands: tests execute it with `batch_execute`. Splitting it would require updating tests and the Cornucopia command together.

## Schema change workflow

1. Edit `sql/schema/schema.sql` to describe the desired final state. Follow identifier rules (PostgreSQL-generated UUIDv7, UUID FKs) and provide the indexes required by listing queries.
2. Regenerate Cornucopia from the schema against a disposable PostgreSQL 18 server:

   ```sh
   cornucopia fresh --url 'postgres://user:password@localhost:5432' sql/schema/schema.sql
   ```

   Do not edit `crates/database` manually. `cornucopia.toml` sets the generated `deadpool-postgres` version to the one `wernyx` re-exports; keep them aligned when wernyx updates it.
3. Run tests, including PostgreSQL tests that create an isolated schema from `schema.sql`, and schema workflow tests:

   ```sh
   TEST_DATABASE_URL='postgres://...' cargo test --test schema_tooling -- --ignored
   ```

   In a temporary database they create and drop, these check that applying to an empty database has no hazards and leaves an empty `plan`, and that `crates/database` matches Cornucopia output. They need `pg-schema-diff` and `cornucopia` in `PATH` (or `PG_SCHEMA_DIFF` / `CORNUCOPIA`). `tests/architecture.rs`, included in `cargo test`, also rejects migration directories, non-UUIDv7 keys, unnamed constraints, extensions without an explicit schema, and `psql` meta-commands.
4. Review the plan against the target database:

   ```sh
   pg-schema-diff plan --from-dsn "$DATABASE_URL" --to-dir sql/schema
   ```

5. Apply it, explicitly authorizing only reviewed hazards:

   ```sh
   pg-schema-diff apply --from-dsn "$DATABASE_URL" --to-dir sql/schema --allow-hazards INDEX_BUILD
   ```

A new empty database uses the same `apply`; `psql` is not needed.

If the connection URL contains `sslmode=require`, pg-schema-diff uses it as supplied. Do not put credentials in commands retained in shell history or shared logs; use `PGPASSWORD` or a credentials file.

## Extensions

The schema declares no extensions yet. An extension is declared in `schema.sql` too, with an explicit schema, as the reference application ([`.wernyx/wernyx-starter/reference/backend`](../../../.wernyx/wernyx-starter/reference/backend/docs/ai/database-schema.md#extensions)) does for `pg_trgm`: `CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA public;`. Dependent objects use qualified references (`public.gin_trgm_ops`) rather than relying on `search_path`, so they also work in tests that create tables in isolated schemas. pg-schema-diff schedules `CREATE EXTENSION` before dependent indexes. Also create it in `create_schema` (`src/modules/test_database_tests.rs`): concurrent tests cannot each run `CREATE EXTENSION IF NOT EXISTS` safely.

A trusted extension such as `pg_trgm` (PostgreSQL 13+) needs only the database `CREATE` privilege, without superuser access. An untrusted extension requires an administrator to install it before applying the plan; agree on this before adding one.

## Hazards

pg-schema-diff annotates dangerous statements, and `apply` fails if the plan includes hazards not authorized with `--allow-hazards`.

- `INDEX_BUILD`: common when adding indexes; they are built with `CONCURRENTLY`. May be authorized after reviewing table size.
- `DELETES_DATA`: the plan drops a column or table containing data. **Never authorize without human review**, even if the change looks like a rename.
- Any other hazard (locking, performance, dependencies): read its description and decide explicitly. Do not authorize hazards in bulk.

Coding agents must not run `apply` against shared, remote, or production databases: only local databases or disposable containers. They present the plan for review.

## What pg-schema-diff cannot solve

The tool compares structure, not data. Verified with PostgreSQL 18:

| Change | Generated operation | Consequence |
|---|---|---|
| Rename a column | New `ADD COLUMN` + old `DROP COLUMN`, with `DELETES_DATA` | Column data is lost |
| Add a `NOT NULL` column without a default to a populated table | `ADD COLUMN ... NOT NULL`, without a hazard | Validation passes (the temporary database is empty), but `apply` fails on the real database |
| Change a type requiring conversion or remap references | Recreation or error | Cannot be expressed declaratively |

Also, `apply` **is not atomic**: it executes statements separately (`CONCURRENTLY` cannot run in a transaction), so a failure leaves part of the plan applied. Fix the cause and rerun `plan`/`apply`: it converges from the actual state. Do not repair the database manually.

The plan is computed against each database when applied: diverged environments receive different plans. Review each environment's plan, not just development's.

### Changes affecting existing data

Use phases, each with its own deployment:

1. **Expand**: add compatible structures (nullable or defaulted column, new table) and deploy code that writes both formats.
2. **Backfill**: populate existing data with idempotent SQL, reviewed and executed by a person. Do not store it as a migration in this repository.
3. **Contract**: once code no longer uses the old structure, tighten constraints (`NOT NULL`) or remove obsolete objects in `schema.sql`, reviewing the corresponding `DELETES_DATA` hazard.

Renaming follows the same procedure: new column, data copy, then removal of the old column. An agent detecting a change that transforms existing data must stop and propose phases, not implement it as a single `schema.sql` edit.

### Deployment compatibility

During deployment, the previous code version may still serve requests against the new schema. Apply additive changes first; remove columns, tables, or constraints used by the old version only after retiring it.
