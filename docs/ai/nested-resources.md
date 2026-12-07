# Application nested routes

The generic resource design and placement policy is in the nested resources section of the [wx-api structure guide](../../../wx-api/docs/application-structure.md#nested-resources). Use that guide as the canonical source; this note describes the backend's concrete example.

## Own-products alias

`GET /users/{id}/products` is a `#[wx_resource::operation]` with only `http(...)` (agents use `list_products`), registered with `wx_api::routes!` in `src/modules/products/router.rs`. The attribute declares the full path; `{id}` is the operation's `id` argument and the listing query its other input, and the security comes from the authenticated user, so the route and its OpenAPI come from the same declaration.

- Handler and shared listing DTO: `products/features/`.
- Authorization and operation: `products/application/use_cases.rs`.
- Contracts: `products/domain/`.
- Owner-restricted SQL: `products/infrastructure/postgres_repository.rs`.

The operation belongs to products even though the URL starts with users. The use case requires the parent to match the authenticated local UUID; another UUID returns a result translated by HTTP to `404`, without querying other users' products. Without authentication, the result is `401`.

It reuses the own-products listing from `GET /products`, its filters, sorting, and pagination engine. Both URLs share cursors for the same effective scope, without another query or format. Do not delegate between handlers or use the path ID as the owner without authorization.

The alias does not expand permissions, automatically protect public parent operations, or require nested POST/DELETE routes.

## Future example and evaluation

Product location routes are only a design example and a [model evaluation](model-evaluation.md) task, not implemented endpoints. If added, follow the core template and nested-collections/direct-items policy, authorizing the relationships.

Current tests cover alias equivalence, continuation, and access to another parent. See [pagination](pagination.md) and [authentication](authentication.md) for their specific contracts.
