//! `AGENTS.md` rules checked automatically.
//!
//! A rule checked by a machine no longer depends on the agent remembering it. Error messages
//! state which rule is broken and where it is documented, so whoever breaks it knows how to fix
//! it without searching. Only mechanical rules without false positives are checked; the rest
//! stays in `AGENTS.md` and the guides.
//!
//! `#[cfg(test)]` modules and `tests.rs` / `*_tests.rs` files are ignored: tests deliberately
//! use Axum, fake repositories, and direct SQL.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

use quote::ToTokens as _;
use syn::{
    Attribute, Expr, Item, Lit, UseTree,
    visit::{self, Visit},
};

const STRUCTURE_GUIDE: &str = "wernyx::guides::application_structure";
const ERRORS_GUIDE: &str = "wernyx::guides::errors";
const METRICS_GUIDE: &str = "wernyx::guides::metrics";
const SCHEMA_GUIDE: &str = "docs/ai/database-schema.md";
const PAGINATION_GUIDE: &str = "wernyx::guides::pagination";

// ---------------------------------------------------------------------------------------------
// Module structure
// ---------------------------------------------------------------------------------------------

/// Files every entity module in `src/modules/<resource>/` must have.
const REQUIRED_MODULE_FILES: &[&str] = &[
    "mod.rs",
    "router.rs",
    "domain/mod.rs",
    "domain/model.rs",
    "domain/repository.rs",
    "application/mod.rs",
    "application/use_cases.rs",
    "infrastructure/mod.rs",
    "infrastructure/postgres_repository.rs",
    "features/mod.rs",
];

/// Files of a process module: it coordinates other modules through their `api.rs`, without
/// tables. It is recognized by having no `infrastructure/`.
const REQUIRED_PROCESS_FILES: &[&str] = &[
    "mod.rs",
    "router.rs",
    "application/mod.rs",
    "application/use_cases.rs",
    "features/mod.rs",
];

/// What a process module may not have: it owns no tables or persistence of its own.
const FORBIDDEN_PROCESS_FILES: &[&str] = &["domain/repository.rs", "domain/repository"];

/// Entries allowed in a module's root.
const ALLOWED_MODULE_ENTRIES: &[&str] = &[
    "mod.rs",
    "router.rs",
    // Optional: public interface for other modules ("Between modules").
    "api.rs",
    "tests.rs",
    "domain",
    "application",
    "infrastructure",
    "features",
];

#[test]
fn modules_follow_the_standard_structure() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        let name = rel(&module);
        let (required, rule) = if is_process_module(&module) {
            (
                REQUIRED_PROCESS_FILES,
                "a process module (without infrastructure/) has application/, features/, and router.rs",
            )
        } else {
            (
                REQUIRED_MODULE_FILES,
                "every module has domain/, application/, infrastructure/, features/, and router.rs",
            )
        };
        for required in required {
            if !module.join(required).is_file() {
                violations.push(
                    &name,
                    format!("missing `{required}`"),
                    rule,
                    STRUCTURE_GUIDE,
                );
            }
        }
        if is_process_module(&module) {
            for forbidden in FORBIDDEN_PROCESS_FILES {
                if module.join(forbidden).exists() {
                    violations.push(
                        &name,
                        format!("process module with `{forbidden}`"),
                        "a process module has no tables or repository: it uses the api.rs interfaces of the modules it coordinates",
                        CROSS_MODULE_GUIDE,
                    );
                }
            }
        }
        for entry in read_dir_sorted(&module) {
            let file_name = entry.file_name().unwrap().to_string_lossy().into_owned();
            if !ALLOWED_MODULE_ENTRIES.contains(&file_name.as_str()) {
                violations.push(
                    &rel(&entry),
                    "unexpected entry in the module root".to_owned(),
                    "code goes inside its layer; split files within the layer, without new layers",
                    STRUCTURE_GUIDE,
                );
            }
        }
        let use_cases = module.join("application/use_cases.rs");
        if use_cases.is_file() && !defines_struct(&parse(&use_cases), "UseCases") {
            violations.push(
                &rel(&use_cases),
                "does not define `struct UseCases`".to_owned(),
                "operations are `UseCases` methods in application/use_cases.rs",
                STRUCTURE_GUIDE,
            );
        }
    }
    violations.assert_none("module structure");
}

#[test]
fn layer_mod_files_only_declare_modules() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        let files = [
            "mod.rs",
            "domain/mod.rs",
            "application/mod.rs",
            "infrastructure/mod.rs",
        ];
        for file in files
            .iter()
            .map(|file| module.join(file))
            .filter(|f| f.is_file())
        {
            for item in parse(&file).items {
                if is_cfg_test(item_attrs(&item)) {
                    continue;
                }
                let allowed = matches!(&item, Item::Use(_))
                    || matches!(&item, Item::Mod(module) if module.content.is_none());
                if !allowed {
                    violations.push(
                        &rel(&file),
                        "contains code besides `mod` and `use` declarations".to_owned(),
                        "module and layer mod.rs files only declare and reexport",
                        STRUCTURE_GUIDE,
                    );
                    break;
                }
            }
        }
    }
    violations.assert_none("declarative mod.rs");
}

#[test]
fn removed_layouts_do_not_come_back() {
    let mut violations = Violations::default();
    for dir in ["src/shared", "src/api_core"] {
        if root().join(dir).exists() {
            violations.push(
                dir,
                "exists".to_owned(),
                "shared infrastructure lives in wernyx; do not keep shared/api_core aliases",
                STRUCTURE_GUIDE,
            );
        }
    }
    violations.assert_none("core boundaries");
}

// ---------------------------------------------------------------------------------------------
// Public API dependencies of wernyx
// ---------------------------------------------------------------------------------------------

const DEPENDENCIES_GUIDE: &str = "wernyx::guides::application_structure, 'Public API dependencies'";

/// Source of the wernyx dependency selected by Cargo.
fn wernyx_dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--locked", "--format-version", "1"])
            .current_dir(root())
            .output()
            .expect("run cargo metadata to find wernyx");
        assert!(
            output.status.success(),
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let metadata: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("parse Cargo metadata");
        let matches: Vec<_> = metadata["packages"]
            .as_array()
            .expect("Cargo metadata contains packages")
            .iter()
            .filter(|package| package["name"] == "wernyx")
            .collect();
        let [wernyx] = matches.as_slice() else {
            panic!(
                "expected one wernyx package in Cargo metadata, found {}",
                matches.len()
            );
        };
        Path::new(
            wernyx["manifest_path"]
                .as_str()
                .expect("wernyx manifest path"),
        )
        .parent()
        .expect("wernyx crate directory")
        .to_owned()
    })
}

/// Crates that `wernyx` reexports (`pub use <crate>;` in wernyx's `src/lib.rs`) because their
/// types appear in its public API.
fn reexported_crates() -> Vec<String> {
    parse(&wernyx_dir().join("src/lib.rs"))
        .items
        .into_iter()
        .filter_map(|item| match item {
            Item::Use(item) if matches!(item.vis, syn::Visibility::Public(_)) => match item.tree {
                UseTree::Name(name) => Some(name.ident.to_string()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// `wernyx::axum::Router` is `axum::Router`: rules that forbid a crate also apply to its
/// reexport.
fn canonical(path: &[String], reexported: &[String]) -> String {
    match path {
        [first, second, ..] if first == "wernyx" && reexported.contains(second) => {
            path[1..].join("::")
        }
        _ => path.join("::"),
    }
}

#[test]
fn public_api_dependencies_have_the_version_of_wernyx() {
    let mut violations = Violations::default();
    let reexported = reexported_crates();
    for expected in [
        "axum",
        "utoipa",
        "validator",
        "uuid",
        "tokio_postgres",
        "anyhow",
    ] {
        assert!(
            reexported.iter().any(|name| name == expected),
            "wernyx must reexport `{expected}`: check the resolved crate's src/lib.rs"
        );
    }

    let lock = read(&root().join("Cargo.lock"));
    for krate in &reexported {
        let package = krate.replace('_', "-");
        let header = format!("name = \"{package}\"");
        let versions: Vec<&str> = lock
            .lines()
            .zip(lock.lines().skip(1))
            .filter(|(name, _)| *name == header)
            .filter_map(|(_, version)| version.strip_prefix("version = "))
            .collect();
        if versions.len() > 1 {
            violations.push(
                "Cargo.lock",
                format!("has {} versions of `{package}`: {}", versions.len(), versions.join(", ")),
                "types from two versions are not compatible: align the direct dependency with the version in wernyx's Cargo.toml",
                DEPENDENCIES_GUIDE,
            );
        }
    }

    let manifest = read(&root().join("Cargo.toml"));
    for section_name in ["dependencies", "dev-dependencies"] {
        if section(&manifest, section_name)
            .any(|line| line.split(['=', ' ', '.']).next() == Some("axum"))
        {
            violations.push(
                "Cargo.toml",
                format!("declares axum in [{section_name}]"),
                "use wernyx::axum: the application does not need Axum derives",
                DEPENDENCIES_GUIDE,
            );
        }
    }
    violations.assert_none("public API dependencies");
}

// ---------------------------------------------------------------------------------------------
// Dependencies between layers
// ---------------------------------------------------------------------------------------------

struct LayerRule {
    layer: &'static str,
    /// Forbidden external paths (`a::b` prefix).
    external: &'static [&'static str],
    /// Forbidden layers of this crate in `crate::`, `super::`, or `self::` paths.
    internal: &'static [&'static str],
    /// Forbidden identifiers in any path or macro.
    idents: &'static [&'static str],
    rule: &'static str,
}

const LAYER_RULES: &[LayerRule] = &[
    LayerRule {
        layer: "domain",
        external: &[
            "axum",
            "axum_valid",
            "validator",
            "tokio_postgres",
            "deadpool_postgres",
            "database",
            "wernyx::http",
            "wernyx::database",
            "wernyx::application",
            "wernyx::mcp",
            "wernyx_resource::operation",
            "wernyx_resource::crud::Crud",
        ],
        internal: &["application", "infrastructure", "features", "router"],
        idents: &[
            "ApiError",
            "ApplicationError",
            "CurrentUser",
            "OptionalUser",
            "StatusCode",
            "Pool",
            "Transaction",
        ],
        rule: "domain/ contains models and ports without HTTP, PostgreSQL, Cornucopia, or ApplicationError",
    },
    LayerRule {
        layer: "application",
        external: &[
            "axum",
            "axum_valid",
            "validator",
            "tokio_postgres",
            "deadpool_postgres",
            "database",
            "wernyx::http",
            "wernyx::database",
            "wernyx::mcp",
            "wernyx_resource::operation",
        ],
        internal: &["infrastructure", "features", "router"],
        idents: &[
            "ApiError",
            "CurrentUser",
            "OptionalUser",
            "StatusCode",
            "ValidatedJson",
            "ValidatedQuery",
            "Pool",
            "Transaction",
        ],
        rule: "use cases do not use Axum, MCP, CurrentUser, ApiError, or HTTP status codes, and do not open or receive transactions; they receive validated input",
    },
    LayerRule {
        layer: "infrastructure",
        external: &[
            "axum",
            "axum_valid",
            "validator",
            "wernyx::http",
            "wernyx::application",
            "wernyx::mcp",
            "wernyx_resource::operation",
            "wernyx_resource::crud::Crud",
        ],
        internal: &["application", "features", "router"],
        idents: &[
            "ApiError",
            "ApplicationError",
            "CurrentUser",
            "OptionalUser",
            "StatusCode",
        ],
        rule: "the adapter returns domain outcome enums; it knows nothing of HTTP or ApplicationError",
    },
    LayerRule {
        layer: "features",
        external: &[
            "tokio_postgres",
            "deadpool_postgres",
            "database",
            "wernyx::database",
        ],
        internal: &["infrastructure"],
        idents: &["Pool", "Transaction"],
        rule: "handler → use case → repository; the handler does not touch persistence",
    },
];

// ---------------------------------------------------------------------------------------------
// Between modules
// ---------------------------------------------------------------------------------------------

const CROSS_MODULE_GUIDE: &str = "wernyx::guides::application_structure, 'Between modules'";

/// Module path of a file in `src/` (`src/modules/users/mod.rs` → `modules::users`).
fn module_path_of(file: &Path) -> Vec<String> {
    let relative = file
        .strip_prefix(root().join("src"))
        .expect("file outside src/");
    let mut segments: Vec<String> = relative
        .with_extension("")
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    if segments.last().is_some_and(|last| last == "mod") {
        segments.pop();
    }
    segments
}

/// Absolute in-crate path of a `crate::`, `self::`, or `super::` path; `None` for external or
/// unprefixed paths.
fn resolve_in_crate(module: &[String], path: &[String]) -> Option<Vec<String>> {
    match path.first().map(String::as_str) {
        Some("crate") => Some(path[1..].to_vec()),
        Some("self") => Some([module, &path[1..]].concat()),
        Some("super") => {
            let supers = path
                .iter()
                .take_while(|segment| *segment == "super")
                .count();
            let base = module.len().checked_sub(supers)?;
            Some([&module[..base], &path[supers..]].concat())
        }
        _ => None,
    }
}

/// Edge `(module, module it uses)` or `(file, path)`.
type Pair = (String, String);

/// Modules of `src/modules` that each module uses, according to its `crate::`/`super::` paths.
/// Also returns the paths that do not go through `api`.
fn cross_module_references() -> (Vec<Pair>, Vec<Pair>) {
    let mut edges = Vec::new();
    let mut outside_api = Vec::new();
    for module in module_dirs() {
        let name = module.file_name().unwrap().to_string_lossy().into_owned();
        for file in production_files(&module) {
            let module_path = module_path_of(&file);
            for path in &References::of(&parse(&file)).paths {
                let Some(resolved) = resolve_in_crate(&module_path, path) else {
                    continue;
                };
                let [first, other, rest @ ..] = resolved.as_slice() else {
                    continue;
                };
                if first != "modules" || *other == name {
                    continue;
                }
                if !edges.contains(&(name.clone(), other.clone())) {
                    edges.push((name.clone(), other.clone()));
                }
                if rest.first().is_none_or(|segment| segment != "api") {
                    outside_api.push((rel(&file), resolved.join("::")));
                }
            }
        }
    }
    (edges, outside_api)
}

#[test]
fn modules_only_use_the_public_api_of_others() {
    let mut violations = Violations::default();
    for (file, path) in cross_module_references().1 {
        violations.push(
            &file,
            format!("uses {path}"),
            "a module imports from another only what it publishes in its api.rs; never its UseCases, repository, domain models, features, or router",
            CROSS_MODULE_GUIDE,
        );
    }
    violations.assert_none("dependencies between modules");
}

#[test]
fn module_dependencies_have_no_cycles() {
    let (edges, _) = cross_module_references();
    let mut violations = Violations::default();
    if let Some(cycle) = find_cycle(&edges) {
        violations.push(
            "src/modules",
            format!("dependency cycle: {}", cycle.join(" → ")),
            "the module graph is acyclic: an operation joining two modules that need each other belongs in a process module",
            CROSS_MODULE_GUIDE,
        );
    }
    violations.assert_none("cycles between modules");
}

/// First cycle of the directed graph, closed on its start node (`a → b → a`).
fn find_cycle(edges: &[(String, String)]) -> Option<Vec<String>> {
    fn visit(
        node: &str,
        edges: &[(String, String)],
        stack: &mut Vec<String>,
        done: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        if let Some(start) = stack.iter().position(|n| n == node) {
            let mut cycle = stack[start..].to_vec();
            cycle.push(node.to_owned());
            return Some(cycle);
        }
        if done.iter().any(|n| n == node) {
            return None;
        }
        stack.push(node.to_owned());
        for (_, to) in edges.iter().filter(|(from, _)| from == node) {
            if let Some(cycle) = visit(to, edges, stack, done) {
                return Some(cycle);
            }
        }
        stack.pop();
        done.push(node.to_owned());
        None
    }
    let mut done = Vec::new();
    edges
        .iter()
        .find_map(|(from, _)| visit(from, edges, &mut Vec::new(), &mut done))
}

#[test]
fn cycles_are_detected() {
    let edge = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let acyclic = [
        edge("account", "users"),
        edge("account", "products"),
        edge("products", "users"),
    ];
    assert_eq!(find_cycle(&acyclic), None);
    let cyclic = [edge("a", "b"), edge("b", "c"), edge("c", "b")];
    assert_eq!(
        find_cycle(&cyclic),
        Some(vec!["b".to_owned(), "c".to_owned(), "b".to_owned()])
    );
}

fn is_process_module(module: &Path) -> bool {
    !module.join("infrastructure").exists()
}

#[test]
fn cross_module_paths_are_resolved() {
    let module = ["modules", "products", "features", "list_products"].map(String::from);
    let path = |text: &str| text.split("::").map(String::from).collect::<Vec<_>>();
    assert_eq!(
        resolve_in_crate(
            &module,
            &path("super::super::super::users::application::UseCases")
        ),
        Some(path("modules::users::application::UseCases"))
    );
    assert_eq!(
        resolve_in_crate(&module, &path("crate::modules::users::api::AppUser")),
        Some(path("modules::users::api::AppUser"))
    );
    assert_eq!(
        resolve_in_crate(&module, &path("wernyx::http::ApiError")),
        None
    );
}

const COMPONENTS_GUIDE: &str = "wernyx::guides::components, 'Configuration from code'";

/// Functions that would change configuration or the subscriber behind `wernyx::run`'s back.
const FORBIDDEN_CONFIGURATION_CALLS: &[(&str, &str)] = &[
    (
        "set_var",
        "configure from code with Components::database_with / cursors_with; set_var is unsafe in Rust 2024 and not safe with Tokio threads",
    ),
    (
        "remove_var",
        "configure from code with Components::database_with / cursors_with; remove_var is unsafe in Rust 2024 and not safe with Tokio threads",
    ),
    (
        "set_global_default",
        "add layers with Components::tracing_layer: another global subscriber replaces the core's logs",
    ),
];

#[test]
fn configuration_is_passed_to_wernyx_not_patched_around_it() {
    let mut violations = Violations::default();
    for file in production_files(&root().join("src")) {
        let ast = parse(&file);
        let refs = References::of(&ast);
        for (function, rule) in FORBIDDEN_CONFIGURATION_CALLS {
            if refs
                .paths
                .iter()
                .any(|path| path.last().is_some_and(|segment| segment == function))
            {
                violations.push(
                    &rel(&file),
                    format!("uses {function}"),
                    rule,
                    COMPONENTS_GUIDE,
                );
            }
        }
    }
    violations.assert_none("component configuration");
}

#[test]
fn layers_only_depend_on_what_they_may() {
    let mut violations = Violations::default();
    let reexported = reexported_crates();
    for module in module_dirs() {
        for rule in LAYER_RULES {
            for file in production_files(&module.join(rule.layer)) {
                let refs = References::of(&parse(&file));
                for path in &refs.paths {
                    let joined = canonical(path, &reexported);
                    let external = rule.external.iter().find(|prefix| {
                        joined == **prefix || joined.starts_with(&format!("{prefix}::"))
                    });
                    let internal = matches!(
                        path.first().map(String::as_str),
                        Some("crate" | "super" | "self")
                    )
                    .then(|| {
                        rule.internal
                            .iter()
                            .find(|layer| path.iter().any(|s| s == *layer))
                    })
                    .flatten();
                    let ident = rule
                        .idents
                        .iter()
                        .find(|ident| path.iter().any(|s| s == *ident));
                    if let Some(found) = external.or(internal).or(ident) {
                        violations.push(
                            &rel(&file),
                            format!("uses `{joined}` (`{found}`)"),
                            rule.rule,
                            STRUCTURE_GUIDE,
                        );
                    }
                }
                for ident in &refs.macro_idents {
                    if rule.idents.contains(&ident.as_str()) {
                        violations.push(
                            &rel(&file),
                            format!("uses `{ident}` inside a macro"),
                            rule.rule,
                            STRUCTURE_GUIDE,
                        );
                    }
                }
            }
        }
    }
    violations.assert_none("dependencies between layers");
}

// ---------------------------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------------------------

const ROUTES_GUIDE: &str = "wernyx::guides::components, 'Routes and OpenAPI, declared once'";

/// In `router.rs`, the method and path of each handler come only from its `#[utoipa::path]`:
/// registering a route or listing OpenAPI paths by hand lets the router and `/openapi.json`
/// disagree.
#[test]
fn routes_are_declared_once_in_their_openapi_attribute() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        let file = module.join("router.rs");
        if !file.exists() {
            continue;
        }
        let mut finder = ManualRoutes::default();
        finder.visit_file(&parse(&file));
        for what in finder.found {
            violations.push(
                &rel(&file),
                what,
                "register handlers with wernyx::routes! on an OpenApiRouter; the path lives only in #[utoipa::path]",
                ROUTES_GUIDE,
            );
        }
    }
    violations.assert_none("routes");
}

/// Extractors whose rejection would skip the common error envelope (`ApiErrorResponse`) that
/// the OpenAPI document promises for every error.
const RAW_EXTRACTORS: &[(&str, &str)] = &[
    ("Path", "ValidatedPath"),
    ("Query", "ValidatedQuery"),
    ("Json", "ValidatedJson"),
];

#[test]
fn handlers_extract_input_with_the_common_error_envelope() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        for file in production_files(&module.join("features")) {
            let refs = References::of(&parse(&file));
            for (raw, validated) in RAW_EXTRACTORS {
                let imported = refs.paths.iter().any(|path| {
                    path.len() >= 2
                        && path[path.len() - 2] == "extract"
                        && path.last().is_some_and(|last| last == raw)
                });
                if imported {
                    violations.push(
                        &rel(&file),
                        format!("extracts input with axum's `{raw}`"),
                        &format!("use wernyx::http::{validated}: its errors use ApiErrorResponse, as the OpenAPI document states"),
                        ROUTES_GUIDE,
                    );
                }
            }
        }
    }
    violations.assert_none("input extractors");
}

const DTO_GUIDE: &str = "wernyx::guides::components, 'Input declared once'";

#[test]
fn validated_inputs_document_their_rules_with_dto() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        for file in production_files(&module) {
            let mut finder = UndeclaredDtos::default();
            finder.visit_file(&parse(&file));
            for name in finder.found {
                violations.push(
                    &rel(&file),
                    format!("`{name}` derives `Validate` and a utoipa schema without `#[wernyx::dto]`"),
                    "put #[wernyx::dto] above its #[derive(...)]: the OpenAPI constraints and defaults then come from #[validate] and #[serde(default)], and writing them by hand does not compile",
                    DTO_GUIDE,
                );
            }
        }
    }
    violations.assert_none("validated input DTOs");
}

/// Parameters that `wernyx::pagination::PageRequest` declares for every listing.
const PAGE_PARAMETERS: &[&str] = &["limit", "after", "sort", "direction"];

#[test]
fn listing_dtos_take_page_parameters_from_list_query() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        for file in production_files(&module) {
            let mut finder = UndeclaredDtos::default();
            finder.visit_file(&parse(&file));
            for (name, field) in finder.page_fields {
                violations.push(
                    &rel(&file),
                    format!("`{name}` declares the page parameter `{field}`"),
                    "declare only the filters and use `type ListXRequest = ListQuery<XSort, ListXFilters>`; pass `query.page` to `PageQuery::new`",
                    PAGINATION_GUIDE,
                );
            }
        }
    }
    violations.assert_none("listing DTOs");
}

const ENDPOINT_GUIDE: &str = "wernyx::guides::components, 'Operation derived from the signature'";

#[test]
fn handler_security_is_derived_from_the_signature() {
    let mut violations = Violations::default();
    for file in production_files(&root().join("src")) {
        let mut finder = UndeclaredSecurity::default();
        finder.visit_file(&parse(&file));
        for (problem, rule) in finder.found {
            violations.push(&rel(&file), problem, rule, ENDPOINT_GUIDE);
        }
    }
    violations.assert_none("handler security");
}

#[test]
fn undeclared_security_is_detected() {
    let found = |code: &str| {
        let mut finder = UndeclaredSecurity::default();
        finder.visit_file(&syn::parse_file(code).unwrap());
        finder
            .found
            .into_iter()
            .map(|(problem, _)| problem)
            .collect::<Vec<_>>()
    };
    let code = r#"
        #[utoipa::path(get, path = "/a")]
        async fn missing() {}
        #[utoipa::path(get, path = "/b")]
        #[wernyx::endpoint]
        async fn below() {}
        #[wernyx::endpoint]
        #[utoipa::path(get, path = "/c")]
        async fn declared(CurrentUser(user): CurrentUser<User>) {}
        type Me = wernyx::auth::CurrentUser<User>;
        type Maybe = Option<OptionalUser<User>>;
        #[cfg(test)]
        mod tests {
            #[utoipa::path(get, path = "/d")]
            async fn fixture() {}
        }
    "#;
    assert_eq!(
        found(code),
        [
            "`missing` has `#[utoipa::path]` without `#[wernyx::endpoint]` right above it",
            "`below` has `#[utoipa::path]` without `#[wernyx::endpoint]` right above it",
            "type alias `Me` hides `CurrentUser`",
            "type alias `Maybe` hides `OptionalUser`",
        ]
    );
}

/// Handlers outside `#[cfg(test)]` whose `#[utoipa::path]` is not preceded by
/// `#[wernyx::endpoint]`, and type aliases that hide the user extractors from it.
#[derive(Default)]
struct UndeclaredSecurity {
    found: Vec<(String, &'static str)>,
}

impl<'ast> Visit<'ast> for UndeclaredSecurity {
    fn visit_item(&mut self, item: &'ast Item) {
        if !is_cfg_test(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let last = |attribute: &Attribute| {
            attribute
                .path()
                .segments
                .last()
                .map(|segment| segment.ident.to_string())
        };
        let path = function.attrs.iter().position(|attribute| {
            let segments: Vec<String> = attribute
                .path()
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect();
            segments == ["utoipa", "path"]
        });
        if let Some(path) = path {
            let declared =
                path > 0 && last(&function.attrs[path - 1]).as_deref() == Some("endpoint");
            if !declared {
                self.found.push((
                    format!(
                        "`{}` has `#[utoipa::path]` without `#[wernyx::endpoint]` right above it",
                        function.sig.ident
                    ),
                    "put #[wernyx::endpoint] right above #[utoipa::path]: it documents the security that CurrentUser/OptionalUser apply, and writing security(...) by hand does not compile",
                ));
            }
        }
        visit::visit_item_fn(self, function);
    }

    fn visit_item_type(&mut self, alias: &'ast syn::ItemType) {
        let mut idents = Vec::new();
        collect_idents(alias.ty.to_token_stream(), &mut idents);
        for extractor in ["CurrentUser", "OptionalUser"] {
            if idents.iter().any(|ident| ident == extractor) {
                self.found.push((
                    format!("type alias `{}` hides `{extractor}`", alias.ident),
                    "write CurrentUser<User>/OptionalUser<User> in the handler signature: #[wernyx::endpoint] recognises them by name to document the security",
                ));
            }
        }
    }
}

#[test]
fn undeclared_dtos_are_detected() {
    let found = |code: &str| {
        let mut finder = UndeclaredDtos::default();
        finder.visit_file(&syn::parse_file(code).unwrap());
        finder.found
    };
    let code = r#"
        #[derive(Deserialize, ToSchema, Validate)]
        struct Body { #[validate(length(max = 3))] #[schema(max_length = 3)] name: String }
        #[derive(Deserialize, utoipa::IntoParams, validator::Validate)]
        struct Query { limit: u16 }
        #[wernyx::dto]
        #[derive(Deserialize, ToSchema, Validate)]
        struct Declared { name: String }
        #[derive(Serialize, ToSchema)]
        struct Response { name: String }
        #[cfg(test)]
        mod tests {
            #[derive(Deserialize, ToSchema, Validate)]
            struct Fixture { name: String }
        }
    "#;
    assert_eq!(found(code), ["Body", "Query"]);

    let mut finder = UndeclaredDtos::default();
    finder.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(
        finder.page_fields,
        [("Query".to_owned(), "limit".to_owned())]
    );
}

/// Structs outside `#[cfg(test)]` that derive `Validate` and `ToSchema`/`IntoParams` without
/// `#[wernyx::dto]`, and `IntoParams` structs that declare a page parameter.
#[derive(Default)]
struct UndeclaredDtos {
    found: Vec<String>,
    page_fields: Vec<(String, String)>,
}

impl<'ast> Visit<'ast> for UndeclaredDtos {
    fn visit_item(&mut self, item: &'ast Item) {
        if !is_cfg_test(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let mut derives = Vec::new();
        for attribute in item.attrs.iter().filter(|a| a.path().is_ident("derive")) {
            let _ = attribute.parse_nested_meta(|meta| {
                if let Some(last) = meta.path.segments.last() {
                    derives.push(last.ident.to_string());
                }
                Ok(())
            });
        }
        let derives = |name: &str| derives.iter().any(|derive| derive == name);
        let declared = item.attrs.iter().any(|attribute| {
            attribute
                .path()
                .segments
                .last()
                .is_some_and(|last| last.ident == "dto")
        });
        if derives("Validate") && (derives("ToSchema") || derives("IntoParams")) && !declared {
            self.found.push(item.ident.to_string());
        }
        if derives("IntoParams") {
            for field in &item.fields {
                if let Some(ident) = &field.ident
                    && PAGE_PARAMETERS.iter().any(|name| ident == name)
                {
                    self.page_fields
                        .push((item.ident.to_string(), ident.to_string()));
                }
            }
        }
    }
}

#[test]
fn manual_routes_are_detected() {
    let count = |code: &str| {
        let mut finder = ManualRoutes::default();
        finder.visit_file(&syn::parse_file(code).unwrap());
        finder.found.len()
    };
    let manual = r#"
        #[derive(OpenApi)]
        #[openapi(paths(features::me::handler))]
        struct Api;
        fn router() -> Router {
            Router::new().route("/me", get(me)).nest("/a", Router::new())
        }
    "#;
    assert_eq!(count(manual), 4);
    let declared_once = r#"
        fn router() -> OpenApiRouter {
            OpenApiRouter::new().routes(wernyx::routes!(features::me::handler::<R>)).with_state(s)
        }
    "#;
    assert_eq!(count(declared_once), 0);
}

#[derive(Default)]
struct ManualRoutes {
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for ManualRoutes {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if ["route", "nest"].iter().any(|name| call.method == name) {
            self.found.push(format!(
                "registers a path by hand with `.{}(...)`",
                call.method
            ));
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if attribute.path().is_ident("openapi")
            || attribute.to_token_stream().to_string().contains("OpenApi")
        {
            self.found
                .push("declares an OpenAPI document by hand (`#[derive(OpenApi)]`)".to_owned());
        }
        visit::visit_attribute(self, attribute);
    }
}

// ---------------------------------------------------------------------------------------------
// Business errors
// ---------------------------------------------------------------------------------------------

#[test]
fn conflicts_use_stable_documented_codes() {
    let mut violations = Violations::default();
    for module in module_dirs() {
        let openapi: String = production_files(&module.join("features"))
            .iter()
            .map(|file| read(file))
            .collect();
        for file in production_files(&module.join("application")) {
            let mut finder = ConflictFinder::default();
            finder.visit_file(&parse(&file));
            for conflict in finder.conflicts {
                let (Some(code), true) = (&conflict.code, conflict.message_is_literal) else {
                    violations.push(
                        &rel(&file),
                        "`Conflict` without a literal `code` and a fixed `message` (literal or const)".to_owned(),
                        "code and message are fixed text: they never include received values or row data",
                        ERRORS_GUIDE,
                    );
                    continue;
                };
                if !is_snake_case(code) {
                    violations.push(
                        &rel(&file),
                        format!("code `{code}` is not snake_case"),
                        "Conflict.code is stable and snake_case",
                        ERRORS_GUIDE,
                    );
                }
                let documented = openapi.lines().any(|line| {
                    line.contains("status = 409") && line.contains(&format!("`{code}`"))
                });
                if !documented {
                    violations.push(
                        &rel(&file),
                        format!("code `{code}` does not appear in an OpenAPI `status = 409` response in features/"),
                        "document each code in the handler's 409 response",
                        ERRORS_GUIDE,
                    );
                }
            }
        }
    }
    violations.assert_none("business errors");
}

// ---------------------------------------------------------------------------------------------
// Metrics
// ---------------------------------------------------------------------------------------------

#[test]
fn metrics_follow_the_fixed_structure() {
    let mut violations = Violations::default();
    let manifest = read(&root().join("Cargo.toml"));
    for section_name in ["dependencies", "dev-dependencies"] {
        if section(&manifest, section_name).any(|line| line.starts_with("opentelemetry")) {
            violations.push(
                "Cargo.toml",
                format!("declares opentelemetry in [{section_name}]"),
                "use wernyx::opentelemetry, never another API version: metrics would be lost without an error",
                METRICS_GUIDE,
            );
        }
    }
    let modules = root().join("src/modules");
    for file in production_files(&root().join("src")) {
        let ast = parse(&file);
        let refs = References::of(&ast);
        let relative = rel(&file);
        if refs
            .paths
            .iter()
            .any(|path| path.first().is_some_and(|s| s == "opentelemetry"))
        {
            violations.push(
                &relative,
                "imports `opentelemetry` directly".to_owned(),
                "use wernyx::opentelemetry",
                METRICS_GUIDE,
            );
        }
        if file.starts_with(&modules) {
            let in_metrics_file = file.file_name().is_some_and(|name| name == "metrics.rs");
            let layer = file
                .parent()
                .and_then(Path::file_name)
                .and_then(|n| n.to_str());
            let allowed_place =
                in_metrics_file && matches!(layer, Some("application" | "infrastructure"));
            if in_metrics_file && !allowed_place {
                violations.push(
                    &relative,
                    "metrics.rs outside application/ or infrastructure/".to_owned(),
                    "<Module>Metrics lives in application/metrics.rs (or infrastructure/metrics.rs when there is no use case)",
                    METRICS_GUIDE,
                );
            }
            let uses_otel = refs
                .paths
                .iter()
                .any(|path| path.iter().any(|s| s == "opentelemetry"));
            if uses_otel && !in_metrics_file {
                violations.push(
                    &relative,
                    "uses OpenTelemetry outside metrics.rs".to_owned(),
                    "instruments are created in <Module>Metrics; the rest of the module calls its methods",
                    METRICS_GUIDE,
                );
            }
        }
        let mut finder = MetricsInTransaction::default();
        finder.visit_file(&ast);
        if finder.found {
            violations.push(
                &relative,
                "records metrics inside `transaction`".to_owned(),
                "a transaction body may be retried: record after the repository confirms the result",
                METRICS_GUIDE,
            );
        }
    }
    violations.assert_none("metrics");
}

// ---------------------------------------------------------------------------------------------
// Schema and SQL
// ---------------------------------------------------------------------------------------------

#[test]
fn schema_is_declarative_without_migrations() {
    let mut violations = Violations::default();
    for dir in walk_dirs(&root()) {
        if dir.file_name().is_some_and(|name| name == "migrations") {
            violations.push(
                &rel(&dir),
                "migrations directory".to_owned(),
                "there are no migrations: edit sql/schema/schema.sql and apply with pg-schema-diff",
                SCHEMA_GUIDE,
            );
        }
    }
    for entry in read_dir_sorted(&root().join("sql/schema")) {
        if entry.file_name().is_none_or(|name| name != "schema.sql") {
            violations.push(
                &rel(&entry),
                "additional file in sql/schema/".to_owned(),
                "schema.sql is the sole source of desired state",
                SCHEMA_GUIDE,
            );
        }
    }
    violations.assert_none("declarative schema");
}

#[test]
fn schema_follows_identifier_and_constraint_rules() {
    const FILE: &str = "sql/schema/schema.sql";
    let mut violations = Violations::default();
    let schema = read(&root().join(FILE));
    for (number, raw) in schema.lines().enumerate() {
        let line = strip_sql_comment(raw).trim();
        let upper = line.to_uppercase();
        let at = format!("{FILE}:{}", number + 1);
        if line.starts_with('\\') {
            violations.push(
                &at,
                "psql meta-command".to_owned(),
                "plain DDL: tests run it with batch_execute",
                SCHEMA_GUIDE,
            );
        }
        for banned in [
            "SERIAL",
            "BIGSERIAL",
            "SMALLSERIAL",
            "AS IDENTITY",
            "GEN_RANDOM_UUID",
            "UUID_GENERATE_V4",
        ] {
            if contains_word(&upper, banned) {
                violations.push(
                    &at,
                    format!("uses `{banned}`"),
                    "new primary keys are UUID PRIMARY KEY DEFAULT uuidv7()",
                    SCHEMA_GUIDE,
                );
            }
        }
        // Composite keys of join tables (`PRIMARY KEY (a, b)`) are allowed.
        if upper.contains("PRIMARY KEY")
            && !upper.contains("PRIMARY KEY (")
            && !upper.contains("UUID PRIMARY KEY DEFAULT UUIDV7()")
        {
            violations.push(
                &at,
                "primary key that is not `UUID PRIMARY KEY DEFAULT uuidv7()`".to_owned(),
                "PostgreSQL generates IDs with uuidv7()",
                SCHEMA_GUIDE,
            );
        }
        let names_constraint = upper.starts_with("CONSTRAINT ");
        if contains_word(&upper, "REFERENCES") && !names_constraint {
            violations.push(
                &at,
                "foreign key without an explicit name".to_owned(),
                "declare `CONSTRAINT <name> FOREIGN KEY ...`: the adapter translates conflicts by name",
                ERRORS_GUIDE,
            );
        }
        if contains_word(&upper, "UNIQUE")
            && !names_constraint
            && !upper.starts_with("CREATE UNIQUE INDEX")
        {
            violations.push(
                &at,
                "UNIQUE constraint without an explicit name".to_owned(),
                "declare `CONSTRAINT <name> UNIQUE (...)`: the adapter translates conflicts by name",
                ERRORS_GUIDE,
            );
        }
        if upper.starts_with("CREATE EXTENSION") && !upper.contains("WITH SCHEMA") {
            violations.push(
                &at,
                "extension without `WITH SCHEMA`".to_owned(),
                "install extensions with an explicit schema and qualify their objects",
                SCHEMA_GUIDE,
            );
        }
    }
    violations.assert_none("schema rules");
}

/// Schema object with its owning module (`-- Module: <name>` above the `CREATE`).
#[derive(Debug, PartialEq)]
struct OwnedObject {
    name: String,
    owner: Option<String>,
    /// Views are their module's public SQL interface; tables are private.
    view: bool,
    line: usize,
}

fn schema_objects(schema: &str) -> Vec<OwnedObject> {
    let mut objects = Vec::new();
    let mut owner = None;
    for (number, raw) in schema.lines().enumerate() {
        let line = raw.trim();
        if let Some(name) = line.strip_prefix("-- Module:") {
            owner = Some(name.trim().to_owned());
            continue;
        }
        let upper = line.to_uppercase();
        let rest = ["CREATE TABLE ", "CREATE VIEW ", "CREATE OR REPLACE VIEW "]
            .iter()
            .find_map(|prefix| upper.starts_with(prefix).then(|| &line[prefix.len()..]));
        if let Some(rest) = rest {
            let name: String = rest
                .trim_start_matches("IF NOT EXISTS ")
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            objects.push(OwnedObject {
                name,
                owner: owner.take(),
                view: upper.contains(" VIEW "),
                line: number + 1,
            });
        } else if !line.starts_with("--") {
            owner = None;
        }
    }
    objects
}

#[test]
fn modules_only_query_their_own_tables() {
    const SCHEMA: &str = "sql/schema/schema.sql";
    let mut violations = Violations::default();
    let modules: Vec<_> = module_dirs()
        .into_iter()
        .map(|dir| {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            (name, is_process_module(&dir))
        })
        .collect();
    let objects = schema_objects(&read(&root().join(SCHEMA)));
    for object in &objects {
        let at = format!("{SCHEMA}:{}", object.line);
        match &object.owner {
            None => violations.push(
                &at,
                format!("`{}` without `-- Module: <name>` above it", object.name),
                "each table belongs to a module, which is the only one that reads and writes it",
                CROSS_MODULE_GUIDE,
            ),
            Some(owner) => match modules.iter().find(|(name, _)| name == owner) {
                None => violations.push(
                    &at,
                    format!(
                        "`{}` belongs to `{owner}`, which is not a module",
                        object.name
                    ),
                    "the owner is a module in src/modules",
                    CROSS_MODULE_GUIDE,
                ),
                Some((_, true)) => violations.push(
                    &at,
                    format!("`{}` belongs to the process module `{owner}`", object.name),
                    "a process module has no tables",
                    CROSS_MODULE_GUIDE,
                ),
                Some(_) => {}
            },
        }
    }
    for file in files_with_extension(&root().join("sql/queries"), "sql") {
        let module = file.file_stem().unwrap().to_string_lossy().into_owned();
        if !modules
            .iter()
            .any(|(name, process)| *name == module && !process)
        {
            violations.push(
                &rel(&file),
                "does not match any module with tables".to_owned(),
                "a module's queries go in sql/queries/<module>.sql",
                CROSS_MODULE_GUIDE,
            );
            continue;
        }
        let sql: String = read(&file)
            .lines()
            .map(strip_sql_comment)
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase();
        for object in &objects {
            let foreign = object.owner.as_ref().is_some_and(|owner| *owner != module);
            if foreign && !object.view && contains_word(&sql, &object.name) {
                violations.push(
                    &rel(&file),
                    format!(
                        "uses table `{}` of module `{}`",
                        object.name,
                        object.owner.as_deref().unwrap_or_default()
                    ),
                    "a module reads and writes only its own tables: request another module's data through its api.rs or, if a JOIN is needed, through a public view of it",
                    CROSS_MODULE_GUIDE,
                );
            }
        }
    }
    violations.assert_none("tables per module");
}

#[test]
fn schema_owners_are_parsed() {
    let schema = "-- Module: users\nCREATE TABLE users (\n    id UUID\n);\n\n\
                  CREATE TABLE orphan (id UUID);\n\
                  -- Module: products\n-- Intermediate comment\nCREATE VIEW product_counts AS SELECT 1;\n";
    let objects = schema_objects(schema);
    let summary: Vec<_> = objects
        .iter()
        .map(|o| (o.name.as_str(), o.owner.as_deref(), o.view))
        .collect();
    assert_eq!(
        summary,
        [
            ("users", Some("users"), false),
            ("orphan", None, false),
            ("product_counts", Some("products"), true),
        ]
    );
    assert!(contains_word("select * from users u", "users"));
    assert!(!contains_word("where user_id = :user_id", "users"));
}

#[test]
fn list_queries_avoid_offset_and_unstable_plans() {
    let mut violations = Violations::default();
    for file in files_with_extension(&root().join("sql/queries"), "sql") {
        let sql = read(&file);
        for (number, raw) in sql.lines().enumerate() {
            let upper = strip_sql_comment(raw).to_uppercase();
            let at = format!("{}:{}", rel(&file), number + 1);
            if contains_word(&upper, "OFFSET") {
                violations.push(
                    &at,
                    "uses OFFSET".to_owned(),
                    "forward keyset pagination, without OFFSET",
                    PAGINATION_GUIDE,
                );
            }
            if upper
                .split_whitespace()
                .collect::<Vec<_>>()
                .windows(3)
                .any(|w| w == ["NOT", ":HAS_AFTER", "OR"])
            {
                violations.push(
                    &at,
                    "uses `NOT :has_after OR ...`".to_owned(),
                    "two UNION ALL branches gated by :has_after: the OR degrades the generic plan to an OFFSET",
                    PAGINATION_GUIDE,
                );
            }
        }
    }
    violations.assert_none("listing queries");
}

// ---------------------------------------------------------------------------------------------
// Reference collection with syn
// ---------------------------------------------------------------------------------------------

/// Paths (`use`, types, expressions, attributes) and macro identifiers, without `#[cfg(test)]`.
#[derive(Default)]
struct References {
    paths: Vec<Vec<String>>,
    macro_idents: Vec<String>,
}

impl References {
    fn of(file: &syn::File) -> Self {
        let mut references = Self::default();
        references.visit_file(file);
        references
    }
}

impl<'ast> Visit<'ast> for References {
    fn visit_item(&mut self, item: &'ast Item) {
        if !is_cfg_test(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        flatten_use(&item.tree, &mut Vec::new(), &mut self.paths);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.paths
            .push(path.segments.iter().map(|s| s.ident.to_string()).collect());
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        collect_idents(mac.tokens.clone(), &mut self.macro_idents);
        visit::visit_macro(self, mac);
    }
}

fn flatten_use(tree: &UseTree, prefix: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    let leaf = |prefix: &Vec<String>, last: String| {
        let mut path = prefix.clone();
        path.push(last);
        path
    };
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            flatten_use(&path.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(name) => out.push(leaf(prefix, name.ident.to_string())),
        UseTree::Rename(rename) => out.push(leaf(prefix, rename.ident.to_string())),
        UseTree::Glob(_) => out.push(leaf(prefix, "*".to_owned())),
        UseTree::Group(group) => group
            .items
            .iter()
            .for_each(|item| flatten_use(item, prefix, out)),
    }
}

fn collect_idents(tokens: proc_macro2::TokenStream, out: &mut Vec<String>) {
    for token in tokens {
        match token {
            proc_macro2::TokenTree::Ident(ident) => out.push(ident.to_string()),
            proc_macro2::TokenTree::Group(group) => collect_idents(group.stream(), out),
            _ => {}
        }
    }
}

struct Conflict {
    code: Option<String>,
    message_is_literal: bool,
}

/// `...::Conflict { code, message }` constructions outside `#[cfg(test)]`.
#[derive(Default)]
struct ConflictFinder {
    conflicts: Vec<Conflict>,
}

impl<'ast> Visit<'ast> for ConflictFinder {
    fn visit_item(&mut self, item: &'ast Item) {
        if !is_cfg_test(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_expr_struct(&mut self, expr: &'ast syn::ExprStruct) {
        if expr
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == "Conflict")
        {
            let literal = |name: &str| {
                expr.fields
                    .iter()
                    .find_map(|field| match (&field.member, &field.expr) {
                        (syn::Member::Named(member), Expr::Lit(lit)) if member == name => {
                            match &lit.lit {
                                Lit::Str(value) => Some(value.value()),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
            };
            self.conflicts.push(Conflict {
                code: literal("code"),
                // A `const` is also fixed text.
                message_is_literal: literal("message").is_some()
                    || expr.fields.iter().any(|field| {
                        matches!(&field.member, syn::Member::Named(member) if member == "message")
                            && matches!(&field.expr, Expr::Path(_))
                    }),
            });
        }
        visit::visit_expr_struct(self, expr);
    }
}

/// Calls to `transaction(...)` whose arguments mention `metrics`.
#[derive(Default)]
struct MetricsInTransaction {
    found: bool,
}

impl<'ast> Visit<'ast> for MetricsInTransaction {
    fn visit_item(&mut self, item: &'ast Item) {
        if !is_cfg_test(item_attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        let is_transaction = matches!(&*call.func, Expr::Path(path)
            if path.path.segments.last().is_some_and(|s| s.ident == "transaction"));
        if is_transaction {
            let mut mentions = MentionsMetrics::default();
            call.args.iter().for_each(|arg| mentions.visit_expr(arg));
            self.found |= mentions.found;
        }
        visit::visit_expr_call(self, call);
    }
}

#[derive(Default)]
struct MentionsMetrics {
    found: bool,
}

impl<'ast> Visit<'ast> for MentionsMetrics {
    fn visit_ident(&mut self, ident: &'ast proc_macro2::Ident) {
        self.found |= ident == "metrics";
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let mut idents = Vec::new();
        collect_idents(mac.tokens.clone(), &mut idents);
        self.found |= idents.iter().any(|ident| ident == "metrics");
        visit::visit_macro(self, mac);
    }
}

fn defines_struct(file: &syn::File, name: &str) -> bool {
    file.items
        .iter()
        .any(|item| matches!(item, Item::Struct(s) if s.ident == name))
}

fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::ExternCrate(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::ForeignMod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        Item::Mod(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::TraitAlias(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

fn is_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg") && {
            let tokens = attr.meta.to_token_stream().to_string();
            tokens.contains("test") && !tokens.contains("not")
        }
    })
}

// ---------------------------------------------------------------------------------------------
// Utilities
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct Violations(Vec<String>);

impl Violations {
    fn push(&mut self, at: &str, what: String, rule: &str, guide: &str) {
        self.0
            .push(format!("- {at}: {what}.\n  Rule: {rule}.\n  See: {guide}."));
    }

    fn assert_none(self, title: &str) {
        assert!(
            self.0.is_empty(),
            "AGENTS.md violations ({title}):\n{}\n\nFix the code; do not relax this test without agreement.",
            self.0.join("\n")
        );
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rel(path: &Path) -> String {
    path.strip_prefix(root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("could not read {}: {error}", rel(path)))
}

fn parse(path: &Path) -> syn::File {
    syn::parse_file(&read(path))
        .unwrap_or_else(|error| panic!("could not parse {}: {error}", rel(path)))
}

fn read_dir_sorted(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", rel(dir)))
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    entries
}

fn module_dirs() -> Vec<PathBuf> {
    let modules: Vec<_> = read_dir_sorted(&root().join("src/modules"))
        .into_iter()
        .filter(|path| path.is_dir())
        .collect();
    assert!(!modules.is_empty(), "no modules found in src/modules");
    modules
}

/// Repository directories, excluding `target/`, `.git/`, and hidden ones.
fn walk_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for path in read_dir_sorted(dir) {
        let name = path.file_name().unwrap().to_string_lossy();
        if path.is_dir() && name != "target" && !name.starts_with('.') {
            out.push(path.clone());
            out.extend(walk_dirs(&path));
        }
    }
    out
}

fn files_with_extension(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return out;
    }
    for path in read_dir_sorted(dir) {
        if path.is_dir() {
            out.extend(files_with_extension(&path, extension));
        } else if path.extension().is_some_and(|ext| ext == extension) {
            out.push(path);
        }
    }
    out
}

/// Non-test Rust files.
fn production_files(dir: &Path) -> Vec<PathBuf> {
    files_with_extension(dir, "rs")
        .into_iter()
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name != "tests.rs" && !name.ends_with("_tests.rs")
        })
        .collect()
}

/// Non-empty lines of a `[name]` section in a simple TOML file.
fn section<'a>(manifest: &'a str, name: &str) -> impl Iterator<Item = &'a str> {
    let header = format!("[{name}]");
    manifest
        .lines()
        .map(str::trim)
        .skip_while(move |line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

fn strip_sql_comment(line: &str) -> &str {
    line.split("--").next().unwrap_or_default()
}

fn contains_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(index, _)| {
        let before = text[..index].chars().next_back();
        let after = text[index + word.len()..].chars().next();
        let boundary = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        boundary(before) && boundary(after)
    })
}

fn is_snake_case(code: &str) -> bool {
    let mut chars = code.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !code.ends_with('_')
        && !code.contains("__")
}
