-- queries/users.sql

--! delete_user_by_id
DELETE FROM users
WHERE id = :id;

--! get_user_by_identity
SELECT id, email, first_name, last_name
FROM users
WHERE auth_issuer = :issuer AND auth_subject = :subject
  AND email IS NOT NULL;

--! provision_user_by_identity
-- On conflict, only the link is kept; the existing profile is never overwritten.
-- RETURNING also returns the winning user of a concurrent provisioning; `inserted`
-- (xmax = 0) distinguishes the row created by this statement from one that already existed.
INSERT INTO users (first_name, last_name, email, auth_issuer, auth_subject)
VALUES (:name, '', :email, :issuer, :subject)
ON CONFLICT (auth_issuer, auth_subject)
DO UPDATE SET auth_subject = EXCLUDED.auth_subject
RETURNING id, email, first_name, last_name, (xmax = 0) AS inserted;
