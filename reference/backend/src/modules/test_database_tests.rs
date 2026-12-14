//! The PostgreSQL tests share a database and each one builds `sql/schema/schema.sql` in a
//! schema of its own.

use tokio_postgres::Client;

/// Creates `schema` for one test, with the database extensions the schema file needs.
///
/// `CREATE EXTENSION IF NOT EXISTS` is not safe when several tests run it at once (one of them
/// fails with a duplicate key in `pg_extension`), so the extensions are created here first,
/// one test at a time, and the schema file's own statement finds them.
pub async fn create_schema(admin: &Client, schema: &str) -> anyhow::Result<()> {
    admin
        .batch_execute(&format!(
            "BEGIN;
             SELECT pg_advisory_xact_lock(hashtext('wernyx-reference test extensions'));
             CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA public;
             COMMIT;
             CREATE SCHEMA {schema};"
        ))
        .await?;
    Ok(())
}
