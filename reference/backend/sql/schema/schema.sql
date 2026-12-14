-- Complete desired state of the schema. There are no migrations: changes are applied
-- with pg-schema-diff (see docs/ai/database-schema.md). Plain DDL, no psql metacommands.
--
-- Each table belongs to a module, marked with `-- Module: <name>` right above its
-- CREATE TABLE. Only that module's SQL (sql/queries/<name>.sql) reads or writes it
-- (inter-module rules in AGENTS.md); a view marked the same way is the module's public
-- interface.

-- Trigrams for "contains" filters on global tables (wernyx::guides::pagination).
-- In `public` and with the qualified operator, so it does not depend on search_path.
CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA public;

-- Module: users
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    first_name VARCHAR(100) NOT NULL,
    last_name VARCHAR(100) NOT NULL,
    email VARCHAR(320),
    auth_issuer TEXT,
    auth_subject TEXT,
    CONSTRAINT users_auth_identity_unique UNIQUE (auth_issuer, auth_subject),
    CONSTRAINT users_auth_identity_check CHECK (
        (auth_issuer IS NULL AND auth_subject IS NULL)
        OR (auth_issuer IS NOT NULL AND auth_subject IS NOT NULL AND email IS NOT NULL
            AND length(auth_issuer) BETWEEN 1 AND 2048 AND length(auth_subject) BETWEEN 1 AND 512
            AND length(email) > 0)
    )
);

CREATE INDEX users_first_name_id_idx ON users (first_name, id);
CREATE INDEX users_last_name_id_idx ON users (last_name, id);
-- Hybrid search fallback: a single expression with all searchable fields, so that an
-- empty filter ('%') does not force a scan of the whole index.
CREATE INDEX users_search_trgm_idx ON users
    USING gin ((first_name || ' ' || last_name) public.gin_trgm_ops);

-- Module: users
-- One profile per user, created in the same statement as the user (queries/users.sql), so
-- it is part of the user: deleting the user deletes it.
CREATE TABLE profiles (
    user_id UUID NOT NULL,
    bio VARCHAR(500) NOT NULL DEFAULT '',
    language TEXT NOT NULL DEFAULT 'en',
    CONSTRAINT profiles_pkey PRIMARY KEY (user_id),
    CONSTRAINT profiles_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    CONSTRAINT profiles_language_check CHECK (language IN ('en', 'es'))
);

-- Module: products
CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    user_id UUID NOT NULL,
    name VARCHAR(100) NOT NULL,
    description VARCHAR(2000) NOT NULL,
    -- RESTRICT: deleting a user with products fails, and users translates it to
    -- UserDeletion::InUse with database::is_referenced, without knowing this name.
    CONSTRAINT products_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE RESTRICT,
    -- The target of product_variants' composite foreign key: a variant's owner is its product's.
    CONSTRAINT products_id_user_id_key UNIQUE (id, user_id)
);

CREATE INDEX products_user_id_id_idx ON products (user_id, id);
CREATE INDEX products_user_id_name_id_idx ON products (user_id, name, id);

-- Module: products
-- A product's variants. Owned twice: the variant's own user_id scopes its queries without a
-- join, and the composite foreign key makes it the product's owner.
CREATE TABLE product_variants (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    product_id UUID NOT NULL,
    user_id UUID NOT NULL,
    name VARCHAR(100) NOT NULL,
    price_cents BIGINT NOT NULL,
    -- NO ACTION, checked at the end of the statement: deleting a product with variants fails
    -- (409 in_use, through database::is_referenced), and delete_products_by_owner deletes the
    -- owner's variants first in the same statement.
    CONSTRAINT product_variants_product_fkey FOREIGN KEY (product_id, user_id) REFERENCES products(id, user_id),
    CONSTRAINT product_variants_price_cents_check CHECK (price_cents >= 0)
);

CREATE INDEX product_variants_product_id_id_idx ON product_variants (product_id, id);
CREATE INDEX product_variants_user_id_idx ON product_variants (user_id);
