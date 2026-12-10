-- Complete desired state of the schema. There are no migrations: changes are applied
-- with pg-schema-diff (see docs/ai/database-schema.md). Plain DDL, no psql metacommands.
--
-- Each table belongs to a module, marked with `-- Module: <name>` right above its
-- CREATE TABLE. Only that module's SQL (sql/queries/<name>.sql) reads or writes it
-- (inter-module rules in AGENTS.md); a view marked the same way is the module's public
-- interface.

-- Module: users
-- The local user, linked to one external identity (issuer + subject) and provisioned on its
-- first access (queries/users.sql).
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

-- Module: notes
CREATE TABLE notes (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    user_id UUID NOT NULL,
    title VARCHAR(100) NOT NULL,
    body VARCHAR(2000) NOT NULL,
    -- RESTRICT: deleting a user with notes fails, and users translates it to
    -- UserDeletion::InUse with database::is_referenced, without knowing this name.
    CONSTRAINT notes_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE RESTRICT
);

CREATE INDEX notes_user_id_id_idx ON notes (user_id, id);
CREATE INDEX notes_user_id_title_id_idx ON notes (user_id, title, id);
