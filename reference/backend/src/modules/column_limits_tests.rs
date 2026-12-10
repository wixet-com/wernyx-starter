//! The length limits of the request bodies match the columns that store them.
//! TEST_DATABASE_URL=postgres://... cargo test postgres_column_limits -- --ignored
//!
//! A text longer than its column passes validation and fails on insert with a `500`; a column
//! longer than its field is a limit nobody can reach. Each limit is written twice, once in the
//! DTO (`#[validate(length(max = ...))]`, `maxLength` in the contract) and once in
//! `sql/schema/schema.sql` (`VARCHAR(n)`), so this test keeps them equal: it reads the first
//! from `contract/openapi.json` and the second from the database.

use std::collections::BTreeMap;

use anyhow::{Context, ensure};
use serde_json::Value;
use tokio_postgres::NoTls;

/// Where each request body field is stored: `"Schema.property"` → `"table.column"`.
const STORED_IN: &[(&str, &str)] = &[
    ("UserCreateRequest.first_name", "users.first_name"),
    ("UserCreateRequest.last_name", "users.last_name"),
    ("ProfileUpdateRequest.bio", "profiles.bio"),
    ("ProductCreateRequest.name", "products.name"),
    ("ProductCreateRequest.description", "products.description"),
    ("ProductUpdateRequest.name", "products.name"),
    ("ProductUpdateRequest.description", "products.description"),
    ("VariantCreateRequest.name", "product_variants.name"),
    ("VariantUpdateRequest.name", "product_variants.name"),
];

/// Bounded text columns that no request body writes (`"table.column"`).
const NOT_FROM_REQUESTS: &[&str] = &[
    // From the verified token, not from a request body.
    "users.email",
];

/// `"Schema.property"` → `maxLength` of every component schema property that has one.
fn contract_limits() -> anyhow::Result<BTreeMap<String, u64>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/contract/openapi.json");
    let document: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let schemas = document["components"]["schemas"]
        .as_object()
        .context("contract/openapi.json without components.schemas")?;
    let mut limits = BTreeMap::new();
    for (schema, definition) in schemas {
        for (property, field) in definition["properties"].as_object().into_iter().flatten() {
            if let Some(max) = field["maxLength"].as_u64() {
                limits.insert(format!("{schema}.{property}"), max);
            }
        }
    }
    Ok(limits)
}

#[test]
fn every_limited_request_field_says_where_it_is_stored() {
    let limits = contract_limits().unwrap();
    let missing = limits
        .keys()
        .filter(|field| !STORED_IN.iter().any(|(mapped, _)| mapped == field))
        .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "add these fields to STORED_IN with the column that stores them: {missing:?}"
    );
    let unknown = STORED_IN
        .iter()
        .filter(|(field, _)| !limits.contains_key(*field))
        .collect::<Vec<_>>();
    assert!(
        unknown.is_empty(),
        "STORED_IN lists fields without maxLength in the contract: {unknown:?}"
    );
}

#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_column_limits_match_the_request_bodies() -> anyhow::Result<()> {
    let limits = contract_limits()?;
    let url = std::env::var("TEST_DATABASE_URL").context("Set TEST_DATABASE_URL")?;
    let (admin, connection) = tokio_postgres::connect(&url, NoTls).await?;
    let task = tokio::spawn(connection);
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let schema = format!("limits_test_{unique}");
    super::test_database_tests::create_schema(&admin, &schema).await?;
    let result = async {
        admin
            .batch_execute(&format!("SET search_path = {schema}"))
            .await?;
        admin
            .batch_execute(include_str!("../../sql/schema/schema.sql"))
            .await?;
        // `"table.column"` → the `VARCHAR(n)` limit; `TEXT` columns are not listed.
        let columns: BTreeMap<String, Option<i32>> = admin
            .query(
                "SELECT table_name || '.' || column_name, character_maximum_length::int
                 FROM information_schema.columns
                 WHERE table_schema = $1 AND data_type IN ('character varying', 'character')",
                &[&schema],
            )
            .await?
            .into_iter()
            .map(|row| (row.get(0), row.get(1)))
            .collect();

        let mut failures = Vec::new();
        for (field, column) in STORED_IN {
            let max = limits[*field];
            match columns.get(*column) {
                Some(Some(limit)) if u64::try_from(*limit).ok() == Some(max) => {}
                Some(limit) => failures.push(format!(
                    "{field} allows {max} characters, {column} {limit:?}"
                )),
                None => failures.push(format!(
                    "{field} is stored in {column}, which is not a bounded text column"
                )),
            }
        }
        for column in columns.keys() {
            let written = STORED_IN.iter().any(|(_, stored)| stored == column);
            if !written && !NOT_FROM_REQUESTS.contains(&column.as_str()) {
                failures.push(format!(
                    "{column} is bounded: add the field that writes it to STORED_IN, or the \
                     column to NOT_FROM_REQUESTS"
                ));
            }
        }
        ensure!(failures.is_empty(), "{}", failures.join("\n"));
        Ok(())
    }
    .await;
    let cleanup = admin
        .batch_execute(&format!("DROP SCHEMA {schema} CASCADE"))
        .await;
    drop(admin);
    task.await??;
    cleanup?;
    result
}
