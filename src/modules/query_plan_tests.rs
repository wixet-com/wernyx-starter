//! Checks the generic plan of every `--! list_*` query in `sql/queries/`.
//! TEST_DATABASE_URL=postgres://... cargo test postgres_list_query_plans -- --ignored
//!
//! Prepared statements may run with a generic plan, without knowing the values. Each listing
//! must follow one of the templates in `wx_api::guides::pagination`:
//!
//! - Stable (filters within an indexed scope): the cursor position reaches the index
//!   (`Index Cond`), the branch without a cursor is discarded by a `One-Time Filter`, and the
//!   order comes from the index, with no `Sort` or full table scans.
//! - Hybrid search (queries with `:scan_budget`): the fast scan (`CTE fast`) meets the above;
//!   the fallback (`CTE matches`) uses a `*_trgm_idx` index; no full scans or parallel
//!   workers, whose startup would be paid even if the branch does not run.

use std::collections::HashMap;

use anyhow::{Context, bail, ensure};
use serde_json::Value;
use tokio_postgres::{Client, NoTls, SimpleQueryMessage};

/// Listing query with its named parameters replaced by `$n`, as Cornucopia does.
struct ListQuery {
    name: String,
    sql: String,
    after_id: usize,
    hybrid: bool,
}

fn list_queries() -> anyhow::Result<Vec<ListQuery>> {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/sql/queries");
    let mut files = std::fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    files.sort();
    let mut queries = Vec::new();
    for file in files
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
    {
        let content = std::fs::read_to_string(file)?;
        for block in content.split("--! ").skip(1) {
            let (header, body) = block.split_once('\n').context("Query without body")?;
            let name = header.split_whitespace().next().unwrap_or_default();
            if !name.starts_with("list_") {
                continue;
            }
            let body = body
                .lines()
                .filter(|line| !line.trim_start().starts_with("--"))
                .collect::<Vec<_>>()
                .join("\n");
            let (sql, parameters) = positional(&body);
            let after_id = *parameters
                .get("after_id")
                .with_context(|| format!("{name}: the listing does not use :after_id"))?;
            queries.push(ListQuery {
                name: name.to_owned(),
                sql,
                after_id,
                hybrid: parameters.contains_key("scan_budget"),
            });
        }
    }
    Ok(queries)
}

/// Replaces `:name` with `$n` in order of first appearance, leaving `::type` casts untouched.
fn positional(sql: &str) -> (String, HashMap<String, usize>) {
    let chars = sql.chars().collect::<Vec<_>>();
    let mut parameters = HashMap::new();
    let mut output = String::with_capacity(sql.len());
    let mut index = 0;
    while index < chars.len() {
        let is_parameter = chars[index] == ':'
            && (index == 0 || chars[index - 1] != ':')
            && chars
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_lowercase() || *next == '_');
        if !is_parameter {
            output.push(chars[index]);
            index += 1;
            continue;
        }
        let start = index + 1;
        let mut end = start;
        while end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '_') {
            end += 1;
        }
        let name = chars[start..end].iter().collect::<String>();
        let next = parameters.len() + 1;
        let position = *parameters.entry(name).or_insert(next);
        output.push_str(&format!("${position}"));
        index = end;
    }
    (output, parameters)
}

fn nodes<'a>(plan: &'a Value, found: &mut Vec<&'a Value>) {
    found.push(plan);
    for child in plan["Plans"].as_array().into_iter().flatten() {
        nodes(child, found);
    }
}

async fn generic_plan(client: &Client, sql: &str) -> anyhow::Result<Value> {
    let explain = format!("EXPLAIN (GENERIC_PLAN, FORMAT JSON) {sql}");
    for message in client.simple_query(&explain).await? {
        if let SimpleQueryMessage::Row(row) = message {
            let json: Value = serde_json::from_str(row.get(0).context("Empty EXPLAIN")?)?;
            return Ok(json[0]["Plan"].clone());
        }
    }
    bail!("EXPLAIN returned no rows")
}

/// Subtree of the `name` CTE within the plan.
fn cte<'a>(all: &[&'a Value], name: &str) -> Vec<&'a Value> {
    let label = format!("CTE {name}");
    let mut found = Vec::new();
    if let Some(root) = all
        .iter()
        .find(|node| node["Subplan Name"].as_str() == Some(label.as_str()))
    {
        nodes(root, &mut found);
    }
    found
}

fn reaches_index(all: &[&Value], after_id: usize) -> bool {
    let after = format!("${after_id}");
    all.iter().any(|node| {
        node["Index Cond"]
            .as_str()
            .is_some_and(|condition| condition.contains(&after))
    })
}

fn check_hybrid(query: &ListQuery, all: &[&Value]) -> anyhow::Result<()> {
    let name = &query.name;
    for node in all {
        let kind = node["Node Type"].as_str().unwrap_or_default();
        ensure!(kind != "Seq Scan", "{name}: the plan scans the whole table");
        ensure!(
            !matches!(kind, "Gather" | "Gather Merge"),
            "{name}: the plan launches parallel workers"
        );
    }
    let fast = cte(all, "fast");
    ensure!(!fast.is_empty(), "{name}: the fast CTE is missing");
    for node in &fast {
        let kind = node["Node Type"].as_str().unwrap_or_default();
        ensure!(
            !matches!(kind, "Sort" | "Incremental Sort" | "Bitmap Heap Scan"),
            "{name}: the fast scan does not follow the ordered index ({kind})"
        );
    }
    ensure!(
        reaches_index(&fast, query.after_id),
        "{name}: the cursor position does not reach the index in the fast CTE"
    );
    let gates = fast
        .iter()
        .filter(|node| node.get("One-Time Filter").is_some())
        .count();
    ensure!(
        gates >= 2,
        "{name}: the two branches gated by :has_after are missing in the fast CTE"
    );
    let trigram = cte(all, "matches").iter().any(|node| {
        node["Node Type"] == "Bitmap Index Scan"
            && node["Index Name"]
                .as_str()
                .is_some_and(|index| index.ends_with("_trgm_idx"))
    });
    ensure!(
        trigram,
        "{name}: the fallback (CTE matches) does not use a *_trgm_idx index"
    );
    Ok(())
}

fn check(query: &ListQuery, plan: &Value) -> anyhow::Result<()> {
    let mut all = Vec::new();
    nodes(plan, &mut all);
    if query.hybrid {
        return check_hybrid(query, &all);
    }
    let name = &query.name;
    for node in &all {
        let kind = node["Node Type"].as_str().unwrap_or_default();
        ensure!(
            !matches!(kind, "Sort" | "Incremental Sort"),
            "{name}: the plan sorts rows instead of using the index"
        );
        ensure!(
            !matches!(kind, "Seq Scan" | "Bitmap Heap Scan"),
            "{name}: the plan does not scan the index in order ({kind})"
        );
    }
    let gates = all
        .iter()
        .filter(|node| node.get("One-Time Filter").is_some())
        .count();
    ensure!(
        gates >= 2,
        "{name}: the two branches gated by :has_after are missing"
    );
    ensure!(
        reaches_index(&all, query.after_id),
        "{name}: the cursor position does not reach the index as Index Cond"
    );
    Ok(())
}

#[test]
fn positional_parameters_follow_cornucopia_order() {
    let (sql, parameters) = positional("WHERE a = :x AND b::text = :y::text OR c = :x");
    assert_eq!(sql, "WHERE a = $1 AND b::text = $2::text OR c = $1");
    assert_eq!(parameters["y"], 2);
}

#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_list_query_plans() -> anyhow::Result<()> {
    let queries = list_queries()?;
    ensure!(!queries.is_empty(), "No list_* queries found");

    let url = std::env::var("TEST_DATABASE_URL").context("Set TEST_DATABASE_URL")?;
    let (admin, connection) = tokio_postgres::connect(&url, NoTls).await?;
    let task = tokio::spawn(connection);
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let schema = format!("plans_test_{unique}");
    admin
        .batch_execute(&format!("CREATE SCHEMA {schema}"))
        .await?;
    let result = async {
        admin
            .batch_execute(&format!("SET search_path = {schema}"))
            .await?;
        admin
            .batch_execute(include_str!("../../sql/schema/schema.sql"))
            .await?;
        // Enough volume for the planner to choose as it would on a real table.
        admin
            .batch_execute(
                "INSERT INTO users (first_name, last_name)
                 SELECT 'first ' || (g % 5000), 'last ' || (g % 3000)
                 FROM generate_series(1, 50000) g;
                 INSERT INTO products (user_id, name, description)
                 SELECT u.id, 'product ' || g, ''
                 FROM (SELECT id FROM users ORDER BY id LIMIT 20) u, generate_series(1, 2500) g;
                 ANALYZE users; ANALYZE products;",
            )
            .await?;
        let mut failures = Vec::new();
        for query in &queries {
            let plan = generic_plan(&admin, &query.sql)
                .await
                .with_context(|| format!("{}: EXPLAIN failed", query.name))?;
            if let Err(error) = check(query, &plan) {
                failures.push(format!("{error}\n{plan:#}"));
            }
        }
        ensure!(failures.is_empty(), "{}", failures.join("\n\n"));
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
