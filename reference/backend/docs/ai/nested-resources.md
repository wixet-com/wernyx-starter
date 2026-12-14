# Application nested routes

The generic resource design and placement policy is in the nested resources section of the [wernyx structure guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/application-structure.md#nested-resources). Use that guide as the canonical source; this note describes the backend's concrete example.

## Own-products alias

`GET /users/{id}/products` is a `#[wernyx_resource::operation]` with only `http(...)` (agents use `list_products`), listed in `custom` of the `Products` declaration (`src/modules/products/features/mod.rs`), so it is one of the routes of `products::router::endpoints`. The attribute declares the full path; `{id}` is the operation's `id` argument and the listing query its other input, and the security comes from the authenticated user, so the route and its OpenAPI come from the same declaration.

- Handler and shared listing DTO: `products/features/`.
- Authorization and operation: `products/application/use_cases.rs`.
- Contracts: `products/domain/`.
- Owner-restricted SQL: `products/infrastructure/postgres_repository.rs`.

The operation belongs to products even though the URL starts with users. The use case requires the parent to match the authenticated local UUID; another UUID returns a result translated by HTTP to `404`, without querying other users' products. Without authentication, the result is `401`.

It reuses the own-products listing from `GET /products`, its filters, sorting, and pagination engine. Both URLs share cursors for the same effective scope, without another query or format. Do not delegate between handlers or use the path ID as the owner without authorization.

The alias does not expand permissions, automatically protect public parent operations, or require nested POST/DELETE routes.

## Product variants

A product's variants are a collection nested in the user's products, declared with `resource!`'s `parent` in `products/features/variants.rs` (wernyx-resource decision 0007): `GET`/`POST /products/{product_id}/variants` list and create under the product, and `GET`/`PATCH`/`DELETE /variants/{id}` reach a variant by its own id (nested collection, direct items). The tools are `list_variants` (`{"product_id": …, "query": {…}}`), `create_variant` (`{"product_id": …, "variant": {…}}`), `get_variant`, `update_variant` and `delete_variant`.

- Listing or creating under another user's product or a missing one is `404`; an owned product without variants is an empty page. The cursor is bound to the owner and the product: a cursor of one product is `400` under another.
- `product_variants` has its own `user_id`, so the variant's own operations are scoped by the owner without a join, and a composite foreign key `(product_id, user_id) → products (id, user_id)` keeps it equal to the product's owner. The create is one statement (`INSERT … SELECT … WHERE EXISTS`).
- Deleting a product with variants is `409 in_use` (the foreign key, through `database::is_referenced` and `wernyx_resource::crud::InUse`); the client deletes the variants first. Account deletion (`delete_products_by_owner`) deletes the owner's variants and products in one statement.
- Tests: the owned-resource contract with `OwnedResource::parent`, validation and tool shape in `products/features/variants_tests.rs`; the SQL, the foreign key and the price check in `product_integration_tests.rs`.

## Future example and evaluation

Product location routes are only a design example and a [model evaluation](model-evaluation.md) task, not implemented endpoints. If added, follow the core template and nested-collections/direct-items policy, as the variants do.

Current tests cover alias equivalence, continuation, and access to another parent. See [pagination](pagination.md) and [authentication](authentication.md) for their specific contracts.
