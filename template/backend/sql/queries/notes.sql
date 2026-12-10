--! create_note
INSERT INTO notes (user_id, title, body)
VALUES (:user_id, :title, :body)
RETURNING id, user_id, title, body;

--! get_note
-- The owner is part of the condition: another user's note is not found.
SELECT id, user_id, title, body
FROM notes
WHERE id = :id AND user_id = :user_id;

--! update_note (title?, body?)
-- A NULL field keeps its value. Another user's note updates no row.
UPDATE notes
SET title = COALESCE(:title, title),
    body = COALESCE(:body, body)
WHERE id = :id AND user_id = :user_id
RETURNING id, user_id, title, body;

--! delete_note_by_id
DELETE FROM notes
WHERE id = :id AND user_id = :user_id;

--! delete_notes_by_owner
-- Idempotent: with no notes it deletes zero rows. First step of account deletion.
DELETE FROM notes
WHERE user_id = :user_id;

--! list_notes_by_id_asc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, title, body FROM notes
    WHERE user_id = :user_id
      AND strpos(lower(title), lower(:filter_title::text)) > 0
)
SELECT id, user_id, title, body FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND id > :after_id::uuid
     ORDER BY id ASC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY id ASC LIMIT :page_limit::bigint)
) page
ORDER BY id ASC;

--! list_notes_by_id_desc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, title, body FROM notes
    WHERE user_id = :user_id
      AND strpos(lower(title), lower(:filter_title::text)) > 0
)
SELECT id, user_id, title, body FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND id < :after_id::uuid
     ORDER BY id DESC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY id DESC LIMIT :page_limit::bigint)
) page
ORDER BY id DESC;

--! list_notes_by_title_asc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, title, body FROM notes
    WHERE user_id = :user_id
      AND strpos(lower(title), lower(:filter_title::text)) > 0
)
SELECT id, user_id, title, body FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND (title, id) > (:after_title::text, :after_id::uuid)
     ORDER BY title ASC, id ASC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY title ASC, id ASC LIMIT :page_limit::bigint)
) page
ORDER BY title ASC, id ASC;

--! list_notes_by_title_desc
WITH filtered AS NOT MATERIALIZED (
    SELECT id, user_id, title, body FROM notes
    WHERE user_id = :user_id
      AND strpos(lower(title), lower(:filter_title::text)) > 0
)
SELECT id, user_id, title, body FROM (
    (SELECT * FROM filtered
     WHERE :has_after::boolean AND (title, id) < (:after_title::text, :after_id::uuid)
     ORDER BY title DESC, id DESC LIMIT :page_limit::bigint)
    UNION ALL
    (SELECT * FROM filtered
     WHERE NOT :has_after::boolean
     ORDER BY title DESC, id DESC LIMIT :page_limit::bigint)
) page
ORDER BY title DESC, id DESC;
