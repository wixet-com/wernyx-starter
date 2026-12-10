--! create_product
INSERT INTO products (user_id, name, description)
VALUES (:user_id, :name, :description)
RETURNING id, user_id, name, description;

--! get_product
-- The owner is part of the condition: another user's product is not found.
SELECT id, user_id, name, description
FROM products
WHERE id = :id AND user_id = :user_id;

--! update_product (name?, description?)
-- A NULL field keeps its value. Another user's product updates no row.
UPDATE products
SET name = COALESCE(:name, name),
    description = COALESCE(:description, description)
WHERE id = :id AND user_id = :user_id
RETURNING id, user_id, name, description;

--! delete_product_by_id
DELETE FROM products
WHERE id = :id AND user_id = :user_id;

--! count_products_by_owner
-- Scans only the owner's range of the products_user_id_id_idx index.
SELECT count(*) AS product_count
FROM products
WHERE user_id = :user_id;

--! delete_products_by_owner
-- Idempotent: with no products it deletes zero rows. First step of account deletion. The
-- owner's variants go first, in the same statement: the foreign key is checked at its end.
WITH variants AS (
    DELETE FROM product_variants WHERE user_id = :user_id
)
DELETE FROM products
WHERE user_id = :user_id;

--! list_products_by_id_asc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, name, description FROM products
    WHERE user_id = :user_id
      AND strpos(lower(name), lower(:filter_name::text)) > 0
)
SELECT id, user_id, name, description FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND id > :after_id::uuid
     ORDER BY id ASC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY id ASC LIMIT :page_limit::bigint)
) page
ORDER BY id ASC;

--! list_products_by_id_desc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, name, description FROM products
    WHERE user_id = :user_id
      AND strpos(lower(name), lower(:filter_name::text)) > 0
)
SELECT id, user_id, name, description FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND id < :after_id::uuid
     ORDER BY id DESC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY id DESC LIMIT :page_limit::bigint)
) page
ORDER BY id DESC;

--! list_products_by_name_asc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, name, description FROM products
    WHERE user_id = :user_id
      AND strpos(lower(name), lower(:filter_name::text)) > 0
)
SELECT id, user_id, name, description FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND (name, id) > (:after_name::text, :after_id::uuid)
     ORDER BY name ASC, id ASC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY name ASC, id ASC LIMIT :page_limit::bigint)
) page
ORDER BY name ASC, id ASC;

--! list_products_by_name_desc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, name, description FROM products
    WHERE user_id = :user_id
      AND strpos(lower(name), lower(:filter_name::text)) > 0
)
SELECT id, user_id, name, description FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND (name, id) < (:after_name::text, :after_id::uuid)
     ORDER BY name DESC, id DESC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY name DESC, id DESC LIMIT :page_limit::bigint)
) page
ORDER BY name DESC, id DESC;

--! create_variant
-- Adds nothing when the product is missing or another user's: the caller answers not_found.
INSERT INTO product_variants (product_id, user_id, name, price_cents)
SELECT :product_id, :user_id, :name, :price_cents
WHERE EXISTS (SELECT 1 FROM products WHERE id = :product_id AND user_id = :user_id)
RETURNING id, product_id, user_id, name, price_cents;

--! get_variant
SELECT id, product_id, user_id, name, price_cents
FROM product_variants
WHERE id = :id AND user_id = :user_id;

--! update_variant (name?, price_cents?)
-- A NULL field keeps its value. Another user's variant updates no row.
UPDATE product_variants
SET name = COALESCE(:name, name),
    price_cents = COALESCE(:price_cents, price_cents)
WHERE id = :id AND user_id = :user_id
RETURNING id, product_id, user_id, name, price_cents;

--! delete_variant
DELETE FROM product_variants
WHERE id = :id AND user_id = :user_id;

--! owns_product
-- Whether the product is the owner's: an empty listing and another user's product differ.
SELECT EXISTS (SELECT 1 FROM products WHERE id = :product_id AND user_id = :user_id) AS owned;

--! list_variants_by_id_asc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, product_id, user_id, name, price_cents FROM product_variants
    WHERE product_id = :product_id AND user_id = :user_id
)
SELECT id, product_id, user_id, name, price_cents FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND id > :after_id::uuid
     ORDER BY id ASC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY id ASC LIMIT :page_limit::bigint)
) page
ORDER BY id ASC;

--! list_variants_by_id_desc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, product_id, user_id, name, price_cents FROM product_variants
    WHERE product_id = :product_id AND user_id = :user_id
)
SELECT id, product_id, user_id, name, price_cents FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND id < :after_id::uuid
     ORDER BY id DESC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY id DESC LIMIT :page_limit::bigint)
) page
ORDER BY id DESC;
