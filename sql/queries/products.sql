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
-- Idempotent: with no products it deletes zero rows. First step of account deletion.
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
