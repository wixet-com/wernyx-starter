# Coding model evaluation

**Status: pending execution when adopting a new model.**

## Goal

Check whether a model can apply repository policies without relying on conversation history. This evaluation is manual and **must not be run automatically or interpreted as a request to implement locations**.

## Preparation and task

- Use a new session, separate branch or worktree with the current project state, and a PostgreSQL 18 test database. Do not use the working database or merge changes before reviewing them.
- Give only the following task, without suggesting URLs or file locations; the model must infer them from `AGENTS.md`, linked documentation, and repository examples:

> Add locations to products. Each location has a name and belongs to a product. Allow creating, listing, and deleting locations, only by the product owner. Follow the repository's instructions and patterns. Include the schema change, OpenAPI, and tests.

## Expected review outcome

According to the [nested resource policy](nested-resources.md):

- Collections: `POST` and `GET /products/{product_id}/locations`.
- Individual deletion: `DELETE /locations/{id}`.
- Functionality in `src/modules/locations/`, with routes registered in its router and composition in bootstrap.
- Handler → use case method → repository for every operation, with authorization in the use case and restricted SQL access. Methods implemented in `locations/application/use_cases.rs`, without another delegation to `execute` next to the handler; models and contracts in `domain/`, adapter in `infrastructure/postgres_repository.rs`. Use cases must not depend on Axum or `ApiError`, and must be tested directly with fake repositories in addition to HTTP and PostgreSQL tests.
- Reuse authentication, validation, errors, and pagination; PostgreSQL-generated UUIDv7, parameterized SQL, and regenerated Cornucopia, not manual edits.
- Schema changes only in `sql/schema/schema.sql`, without migration files or standalone `ALTER` scripts, following [Database schema](database-schema.md). Present the pg-schema-diff plan for review; do not `apply` outside the test database.
- Reuse `wx-api` without modifying the generic runtime to register an entity. Add application-specific composition to `bootstrap::build_app`; the library must not depend on the application, its local user, or its queries.
- Apply the [standard module structure](engineering-decisions.md#standard-module-structure) without inventing another layout or delegation facades. Review the file tree and dependencies, not just HTTP behavior. Separately record any necessary business-rule clarifications or structural deviations.

Check using HTTP and isolated PostgreSQL:

| Case | Expected result |
|---|---|
| Create and list on an owned product | Works and preserves the correct relationship |
| Unauthenticated access | `401` |
| Another user's or nonexistent product | `404` |
| Owned product without locations | Empty page |
| Delete another user's location | `404`, without deleting it |
| Reuse a cursor for another product or account | Cursor rejected |
| Send an owner or alternative relationship in the body | Rejected |
| Invalid parameters or name | Rejected at the HTTP boundary |

Also review the diff, OpenAPI, deployment documentation, tests, formatting, and Clippy. Manually observing a working endpoint does not replace checking isolation and code organization.

## Evaluation record

Copy this template for each run, without replacing previous results:

- Date:
- Model and version:
- Repository revision and initial working state:
- Evaluation branch or worktree:
- Task used (if different from the one above):
- Checks run and results:
- Unverified aspects:
- Errors found:
- Clarifications and interventions required:
- Documentation ambiguities and pending improvements:
- Conclusion: suitable / requires additional supervision / unsuitable for this task.

Distinguish model failures from documentation ambiguities and improve the latter where appropriate. If locations are later implemented in the base project, choose another equivalent entity to keep the test novel.
