//! Schema workflow checks (see `docs/ai/database-schema.md`).
//!
//! - `tooling_schema_converges`: on a new database, `pg-schema-diff apply` brings the schema to the
//!   state of `schema.sql` and the next `plan` is empty. Detects objects pg-schema-diff cannot
//!   represent (they would be recreated on every deployment) and new hazards in a clean install.
//! - `tooling_cornucopia_is_up_to_date`: regenerating Cornucopia from `schema.sql` and
//!   `sql/queries/` produces exactly `crates/database`. Detects SQL changed without regenerating
//!   and manual edits to generated code.
//!
//! Ignored by default: they need a **disposable** PostgreSQL 18 server and the tools.
//!
//! ```sh
//! TEST_DATABASE_URL=postgres://user:password@localhost:5432/postgres \
//!   cargo test --test schema_tooling -- --ignored
//! ```
//!
//! `PG_SCHEMA_DIFF` and `CORNUCOPIA` set the binary paths (by default they are looked up in
//! `PATH`). The test only writes to a temporary database it creates and drops itself. Messages
//! never include the URL, which carries credentials.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use tokio_postgres::NoTls;

#[tokio::test]
#[ignore = "requires TEST_DATABASE_URL (disposable PostgreSQL 18) and pg-schema-diff"]
async fn tooling_schema_converges() {
    let url = test_database_url();
    let (admin, connection) = tokio_postgres::connect(&url, NoTls)
        .await
        .expect("could not connect to TEST_DATABASE_URL");
    tokio::spawn(connection);

    let database = format!("wernyx_schema_check_{}", unique_suffix());
    admin
        .batch_execute(&format!("CREATE DATABASE {database}"))
        .await
        .expect("could not create the temporary database");

    let dsn = with_database(&url, &database);
    let result = check_convergence(&dsn);

    admin
        .batch_execute(&format!("DROP DATABASE {database} WITH (FORCE)"))
        .await
        .expect("could not drop the temporary database");
    if let Err(message) = result {
        panic!("{message}");
    }
}

fn check_convergence(dsn: &str) -> Result<(), String> {
    let pg_schema_diff = tool("PG_SCHEMA_DIFF", "pg-schema-diff");
    let schema_dir = root().join("sql/schema");
    let schema_dir = schema_dir.to_str().unwrap();

    let apply = run(Command::new(&pg_schema_diff).args([
        "apply",
        "--from-dsn",
        dsn,
        "--to-dir",
        schema_dir,
        // No --allow-hazards: a clean install of the current schema has none.
        "--skip-confirm-prompt",
    ]))?;
    if !apply.status.success() {
        return Err(format!(
            "pg-schema-diff apply failed on an empty database. If it is due to a hazard, the schema \
             has added an object that pg-schema-diff cannot order safely even in a clean install \
             (e.g. non-SQL functions or sequences without an owner): review it and agree on the \
             exception before authorizing it here (docs/ai/database-schema.md).\n{}",
            stderr(&apply)
        ));
    }

    let plan = run(Command::new(&pg_schema_diff).args([
        "plan",
        "--from-dsn",
        dsn,
        "--to-dir",
        schema_dir,
        "--output-format",
        "json",
    ]))?;
    if !plan.status.success() {
        return Err(format!("pg-schema-diff plan failed:\n{}", stderr(&plan)));
    }
    let plan: serde_json::Value = serde_json::from_slice(&plan.stdout)
        .map_err(|error| format!("unrecognized pg-schema-diff JSON output: {error}"))?;
    let statements = &plan["statements"];
    let converged = statements.is_null() || statements.as_array().is_some_and(Vec::is_empty);
    if !converged {
        return Err(format!(
            "schema.sql does not converge: after applying it, pg-schema-diff still proposes changes. \
             Some object is not represented stably; rewrite it in schema.sql.\n{}",
            serde_json::to_string_pretty(statements).unwrap()
        ));
    }
    Ok(())
}

#[test]
#[ignore = "requires TEST_DATABASE_URL (disposable PostgreSQL 18) and cornucopia"]
fn tooling_cornucopia_is_up_to_date() {
    let server = server_url(&test_database_url());
    let generated = tempdir();
    let destination = generated.join("database");

    let output = run(Command::new(tool("CORNUCOPIA", "cornucopia"))
        .current_dir(root())
        .args(["fresh", "--url", &server, "--destination"])
        .arg(&destination)
        .arg("sql/schema/schema.sql"))
    .unwrap_or_else(|message| panic!("{message}"));
    assert!(
        output.status.success(),
        "cornucopia fresh failed (invalid SQL against the schema?):\n{}",
        stderr(&output)
    );

    let expected = root().join("crates/database");
    let differences = compare_dirs(&expected, &destination);
    let _ = fs::remove_dir_all(&generated);
    assert!(
        differences.is_empty(),
        "crates/database does not match what Cornucopia generates. Regenerate with \
         `cornucopia fresh --url <server> sql/schema/schema.sql` and do not edit the crate by hand \
         (docs/ai/database-schema.md).\n{}",
        differences.join("\n")
    );
}

/// Differences between two trees, ignoring `target/` and `Cargo.lock`.
fn compare_dirs(expected: &Path, actual: &Path) -> Vec<String> {
    let expected_files = files(expected);
    let actual_files = files(actual);
    let mut differences = Vec::new();
    for file in &expected_files {
        if !actual_files.contains(file) {
            differences.push(format!("- extra in crates/database: {}", file.display()));
        } else if fs::read(expected.join(file)).unwrap() != fs::read(actual.join(file)).unwrap() {
            differences.push(format!("- different: {}", file.display()));
        }
    }
    for file in &actual_files {
        if !expected_files.contains(file) {
            differences.push(format!("- missing in crates/database: {}", file.display()));
        }
    }
    differences
}

fn files(dir: &Path) -> Vec<PathBuf> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if path.is_dir() {
                if name != "target" {
                    walk(base, &path, out);
                }
            } else if name != "Cargo.lock" {
                out.push(path.strip_prefix(base).unwrap().to_path_buf());
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn run(command: &mut Command) -> Result<Output, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    // `command` is not formatted: its arguments include the URL with credentials.
    command.output().map_err(|error| {
        format!("could not run `{program}`: {error}. Install it or set its path with the corresponding variable.")
    })
}

fn stderr(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stderr);
    if text.trim().is_empty() {
        String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
        text.into_owned()
    }
}

fn tool(variable: &str, default: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| default.to_owned())
}

fn test_database_url() -> String {
    std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required for this test")
}

/// Replaces the database name in the URL, keeping credentials and parameters.
fn with_database(url: &str, database: &str) -> String {
    let (base, query) = url
        .split_once('?')
        .map_or((url, None), |(b, q)| (b, Some(q)));
    let server = server_url(base);
    match query {
        Some(query) => format!("{server}/{database}?{query}"),
        None => format!("{server}/{database}"),
    }
}

/// URL without database name or parameters, as `cornucopia --url` expects.
fn server_url(url: &str) -> String {
    let url = url.split('?').next().unwrap();
    let authority_start = url.find("://").map_or(0, |index| index + 3);
    match url[authority_start..].find('/') {
        Some(slash) => url[..authority_start + slash].to_owned(),
        None => url.to_owned(),
    }
}

fn tempdir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wernyx-cornucopia-check-{}", unique_suffix()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Unique suffix for the temporary database and directory.
fn unique_suffix() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}_{nanos}", std::process::id())
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn urls_keep_credentials_and_parameters() {
    assert_eq!(
        with_database("postgres://u:p@h:5432/postgres?sslmode=require", "tmp"),
        "postgres://u:p@h:5432/tmp?sslmode=require"
    );
    assert_eq!(
        server_url("postgres://u:p@h:5432/postgres"),
        "postgres://u:p@h:5432"
    );
    assert_eq!(server_url("postgres://u:p@h:5432"), "postgres://u:p@h:5432");
}
