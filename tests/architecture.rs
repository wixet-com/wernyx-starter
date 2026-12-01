//! Reglas de `AGENTS.md` comprobadas automáticamente.
//!
//! Cada regla que verifica una máquina deja de depender de que el agente la recuerde. Los
//! mensajes de error dicen qué regla se incumple y dónde está documentada, para que quien la
//! rompa sepa cómo corregirla sin buscar. Solo se comprueban reglas mecánicas y sin falsos
//! positivos; el resto sigue en `AGENTS.md` y en las guías.
//!
//! Se ignoran los módulos `#[cfg(test)]` y los archivos `tests.rs` / `*_tests.rs`: las pruebas
//! usan Axum, repositorios falsos y SQL directo a propósito.

use std::{
    fs,
    path::{Path, PathBuf},
};

use quote::ToTokens as _;
use syn::{
    Attribute, Expr, Item, Lit, UseTree,
    visit::{self, Visit},
};

const STRUCTURE_GUIDE: &str =
    "wx_api::guides::application_structure (../wx-api/docs/application-structure.md)";
const ERRORS_GUIDE: &str = "wx_api::guides::errors (../wx-api/docs/errors.md)";
const METRICS_GUIDE: &str = "wx_api::guides::metrics (../wx-api/docs/metrics.md)";
const SCHEMA_GUIDE: &str = "docs/ai/database-schema.md";
const PAGINATION_GUIDE: &str = "wx_api::guides::pagination (../wx-api/docs/pagination.md)";

// ---------------------------------------------------------------------------------------------
// Estructura de módulos
// ---------------------------------------------------------------------------------------------

/// Archivos que todo módulo de entidad de `src/modules/<recurso>/` debe tener.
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

/// Archivos de un módulo de proceso: coordina otros módulos por su `api.rs`, sin tablas.
/// Se reconoce porque no tiene `infrastructure/`.
const REQUIRED_PROCESS_FILES: &[&str] = &[
    "mod.rs",
    "router.rs",
    "application/mod.rs",
    "application/use_cases.rs",
    "features/mod.rs",
];

/// Lo que un módulo de proceso no puede tener: no posee tablas ni persistencia propia.
const FORBIDDEN_PROCESS_FILES: &[&str] = &["domain/repository.rs", "domain/repository"];

/// Entradas permitidas en la raíz de un módulo.
const ALLOWED_MODULE_ENTRIES: &[&str] = &[
    "mod.rs",
    "router.rs",
    // Opcional: interfaz pública para otros módulos («Entre módulos»).
    "api.rs",
    // Opcional: compone las tools MCP de `features/`, como `router.rs` los handlers.
    "mcp.rs",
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
                "un módulo de proceso (sin infrastructure/) tiene application/, features/ y router.rs",
            )
        } else {
            (
                REQUIRED_MODULE_FILES,
                "cada módulo tiene domain/, application/, infrastructure/, features/ y router.rs",
            )
        };
        for required in required {
            if !module.join(required).is_file() {
                violations.push(&name, format!("falta `{required}`"), rule, STRUCTURE_GUIDE);
            }
        }
        if is_process_module(&module) {
            for forbidden in FORBIDDEN_PROCESS_FILES {
                if module.join(forbidden).exists() {
                    violations.push(
                        &name,
                        format!("módulo de proceso con `{forbidden}`"),
                        "un módulo de proceso no tiene tablas ni repositorio: usa las interfaces api.rs de los módulos que coordina",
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
                    "entrada no prevista en la raíz del módulo".to_owned(),
                    "el código va dentro de su capa; dividir archivos dentro de la capa, sin capas nuevas",
                    STRUCTURE_GUIDE,
                );
            }
        }
        let use_cases = module.join("application/use_cases.rs");
        if use_cases.is_file() && !defines_struct(&parse(&use_cases), "UseCases") {
            violations.push(
                &rel(&use_cases),
                "no define `struct UseCases`".to_owned(),
                "las operaciones son métodos de `UseCases` en application/use_cases.rs",
                STRUCTURE_GUIDE,
            );
        }
    }
    violations.assert_none("estructura de módulos");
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
                        "contiene código además de declaraciones `mod` y `use`".to_owned(),
                        "los mod.rs de módulo y de capa solo declaran y reexportan",
                        STRUCTURE_GUIDE,
                    );
                    break;
                }
            }
        }
    }
    violations.assert_none("mod.rs declarativos");
}

#[test]
fn removed_layouts_do_not_come_back() {
    let mut violations = Violations::default();
    for dir in ["src/shared", "src/api_core"] {
        if root().join(dir).exists() {
            violations.push(
                dir,
                "existe".to_owned(),
                "la infraestructura común vive en wx-api; no mantener alias shared/api_core",
                STRUCTURE_GUIDE,
            );
        }
    }
    violations.assert_none("límites del core");
}

// ---------------------------------------------------------------------------------------------
// Dependencias de la API pública de wx-api
// ---------------------------------------------------------------------------------------------

const DEPENDENCIES_GUIDE: &str = "wx_api::guides::application_structure (../wx-api/docs/application-structure.md), «Dependencias de la API pública»";

/// Carpeta de wx-api según la dependencia `path` de `Cargo.toml` (`../wx-api`).
fn wx_api_dir() -> PathBuf {
    let manifest = read(&root().join("Cargo.toml"));
    let path = section(&manifest, "dependencies")
        .find(|line| line.split(['=', ' ', '.']).next() == Some("wx-api"))
        .and_then(|line| line.split("path = \"").nth(1))
        .and_then(|rest| rest.split('"').next())
        .expect("Cargo.toml debe declarar `wx-api = { path = \"…\" }` en [dependencies]");
    root().join(path)
}

/// Crates que `wx_api` reexporta (`pub use <crate>;` en `src/lib.rs` de wx-api) porque sus
/// tipos aparecen en su API pública.
fn reexported_crates() -> Vec<String> {
    parse(&wx_api_dir().join("src/lib.rs"))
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

/// `wx_api::axum::Router` es `axum::Router`: las reglas que prohíben un crate se aplican también
/// a su reexportación.
fn canonical(path: &[String], reexported: &[String]) -> String {
    match path {
        [first, second, ..] if first == "wx_api" && reexported.contains(second) => {
            path[1..].join("::")
        }
        _ => path.join("::"),
    }
}

#[test]
fn public_api_dependencies_have_the_version_of_wx_api() {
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
            "wx_api debe reexportar `{expected}`: la prueba no puede leer src/lib.rs de wx-api (../wx-api)"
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
                format!("tiene {} versiones de `{package}`: {}", versions.len(), versions.join(", ")),
                "los tipos de dos versiones no son compatibles: alinear la dependencia directa con la versión del Cargo.toml de wx-api",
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
                format!("declara axum en [{section_name}]"),
                "usar wx_api::axum: la aplicación no necesita derives de Axum",
                DEPENDENCIES_GUIDE,
            );
        }
    }
    violations.assert_none("dependencias de la API pública");
}

// ---------------------------------------------------------------------------------------------
// Dependencias entre capas
// ---------------------------------------------------------------------------------------------

struct LayerRule {
    layer: &'static str,
    /// Rutas externas prohibidas (prefijo `a::b`).
    external: &'static [&'static str],
    /// Capas del propio crate prohibidas en rutas `crate::`, `super::` o `self::`.
    internal: &'static [&'static str],
    /// Identificadores prohibidos en cualquier ruta o macro.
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
            "wx_api::http",
            "wx_api::database",
            "wx_api::application",
            "wx_api::mcp",
        ],
        internal: &["application", "infrastructure", "features", "router", "mcp"],
        idents: &[
            "ApiError",
            "ApplicationError",
            "CurrentUser",
            "OptionalUser",
            "StatusCode",
            "Pool",
            "Transaction",
        ],
        rule: "domain/ contiene modelos y puertos sin HTTP, PostgreSQL, Cornucopia ni ApplicationError",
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
            "wx_api::http",
            "wx_api::database",
            "wx_api::mcp",
        ],
        internal: &["infrastructure", "features", "router", "mcp"],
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
        rule: "el caso de uso no usa Axum, MCP, CurrentUser, ApiError ni códigos HTTP, ni abre o recibe transacciones; recibe entrada validada",
    },
    LayerRule {
        layer: "infrastructure",
        external: &[
            "axum",
            "axum_valid",
            "validator",
            "wx_api::http",
            "wx_api::application",
            "wx_api::mcp",
        ],
        internal: &["application", "features", "router", "mcp"],
        idents: &[
            "ApiError",
            "ApplicationError",
            "CurrentUser",
            "OptionalUser",
            "StatusCode",
        ],
        rule: "el adaptador devuelve enums de resultado del dominio; no conoce HTTP ni ApplicationError",
    },
    LayerRule {
        layer: "features",
        external: &[
            "tokio_postgres",
            "deadpool_postgres",
            "database",
            "wx_api::database",
        ],
        internal: &["infrastructure"],
        idents: &["Pool", "Transaction"],
        rule: "handler → caso de uso → repositorio; el handler no toca persistencia",
    },
];

// ---------------------------------------------------------------------------------------------
// Entre módulos
// ---------------------------------------------------------------------------------------------

const CROSS_MODULE_GUIDE: &str = "wx_api::guides::application_structure (../wx-api/docs/application-structure.md), «Entre módulos»";

/// Ruta de módulo de un archivo de `src/` (`src/modules/users/mod.rs` → `modules::users`).
fn module_path_of(file: &Path) -> Vec<String> {
    let relative = file
        .strip_prefix(root().join("src"))
        .expect("archivo fuera de src/");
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

/// Ruta absoluta dentro del crate de una ruta `crate::`, `self::` o `super::`; `None` para
/// rutas externas o sin prefijo.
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

/// Arista `(módulo, módulo que usa)` o `(archivo, ruta)`.
type Pair = (String, String);

/// Módulos de `src/modules` que cada módulo usa, según sus rutas `crate::`/`super::`.
/// Devuelve también las rutas que no pasan por `api`.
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
            format!("usa {path}"),
            "un módulo solo importa de otro lo que este publica en su api.rs; nunca sus UseCases, repositorio, modelos de dominio, features ni router",
            CROSS_MODULE_GUIDE,
        );
    }
    violations.assert_none("dependencias entre módulos");
}

#[test]
fn module_dependencies_have_no_cycles() {
    let (edges, _) = cross_module_references();
    let mut violations = Violations::default();
    if let Some(cycle) = find_cycle(&edges) {
        violations.push(
            "src/modules",
            format!("ciclo de dependencias: {}", cycle.join(" → ")),
            "el grafo entre módulos es acíclico: la operación que une a dos módulos que se necesitan pertenece a un módulo de proceso",
            CROSS_MODULE_GUIDE,
        );
    }
    violations.assert_none("ciclos entre módulos");
}

/// Primer ciclo del grafo dirigido, cerrado en su nodo inicial (`a → b → a`).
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
        resolve_in_crate(&module, &path("wx_api::http::ApiError")),
        None
    );
}

const COMPONENTS_GUIDE: &str =
    "wx_api::guides::components (../wx-api/docs/components.md), «Configuración desde código»";

/// Funciones que cambiarían la configuración o el subscriber por detrás de `wx_api::run`.
const FORBIDDEN_CONFIGURATION_CALLS: &[(&str, &str)] = &[
    (
        "set_var",
        "configurar desde código con Components::database_with / cursors_with; set_var es unsafe en Rust 2024 y no es seguro con hilos de Tokio",
    ),
    (
        "remove_var",
        "configurar desde código con Components::database_with / cursors_with; remove_var es unsafe en Rust 2024 y no es seguro con hilos de Tokio",
    ),
    (
        "set_global_default",
        "añadir capas con Components::tracing_layer: otro subscriber global sustituye los logs del core",
    ),
];

#[test]
fn configuration_is_passed_to_wx_api_not_patched_around_it() {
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
                    format!("usa {function}"),
                    rule,
                    COMPONENTS_GUIDE,
                );
            }
        }
    }
    violations.assert_none("configuración de los componentes");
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
                            format!("usa `{joined}` (`{found}`)"),
                            rule.rule,
                            STRUCTURE_GUIDE,
                        );
                    }
                }
                for ident in &refs.macro_idents {
                    if rule.idents.contains(&ident.as_str()) {
                        violations.push(
                            &rel(&file),
                            format!("usa `{ident}` dentro de una macro"),
                            rule.rule,
                            STRUCTURE_GUIDE,
                        );
                    }
                }
            }
        }
    }
    violations.assert_none("dependencias entre capas");
}

// ---------------------------------------------------------------------------------------------
// Errores de negocio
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
                        "`Conflict` sin `code` literal y `message` fijo (literal o const)".to_owned(),
                        "code y message son textos fijos: nunca incluyen valores recibidos ni datos de filas",
                        ERRORS_GUIDE,
                    );
                    continue;
                };
                if !is_snake_case(code) {
                    violations.push(
                        &rel(&file),
                        format!("el código `{code}` no está en snake_case"),
                        "Conflict.code es estable y snake_case",
                        ERRORS_GUIDE,
                    );
                }
                let documented = openapi.lines().any(|line| {
                    line.contains("status = 409") && line.contains(&format!("`{code}`"))
                });
                if !documented {
                    violations.push(
                        &rel(&file),
                        format!("el código `{code}` no aparece en una respuesta `status = 409` de OpenAPI en features/"),
                        "documentar cada code en la respuesta 409 del handler",
                        ERRORS_GUIDE,
                    );
                }
            }
        }
    }
    violations.assert_none("errores de negocio");
}

// ---------------------------------------------------------------------------------------------
// Métricas
// ---------------------------------------------------------------------------------------------

#[test]
fn metrics_follow_the_fixed_structure() {
    let mut violations = Violations::default();
    let manifest = read(&root().join("Cargo.toml"));
    for section_name in ["dependencies", "dev-dependencies"] {
        if section(&manifest, section_name).any(|line| line.starts_with("opentelemetry")) {
            violations.push(
                "Cargo.toml",
                format!("declara opentelemetry en [{section_name}]"),
                "usar wx_api::opentelemetry, nunca otra versión de la API: las métricas se perderían sin error",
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
                "importa `opentelemetry` directamente".to_owned(),
                "usar wx_api::opentelemetry",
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
                    "metrics.rs fuera de application/ o infrastructure/".to_owned(),
                    "<Módulo>Metrics vive en application/metrics.rs (o infrastructure/metrics.rs si no hay caso de uso)",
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
                    "usa OpenTelemetry fuera de metrics.rs".to_owned(),
                    "los instrumentos se crean en <Módulo>Metrics; el resto del módulo llama a sus métodos",
                    METRICS_GUIDE,
                );
            }
        }
        let mut finder = MetricsInTransaction::default();
        finder.visit_file(&ast);
        if finder.found {
            violations.push(
                &relative,
                "registra métricas dentro de `transaction`".to_owned(),
                "el cuerpo de una transacción puede repetirse: registrar después de que el repositorio confirme",
                METRICS_GUIDE,
            );
        }
    }
    violations.assert_none("métricas");
}

// ---------------------------------------------------------------------------------------------
// Esquema y SQL
// ---------------------------------------------------------------------------------------------

#[test]
fn schema_is_declarative_without_migrations() {
    let mut violations = Violations::default();
    for dir in walk_dirs(&root()) {
        if dir.file_name().is_some_and(|name| name == "migrations") {
            violations.push(
                &rel(&dir),
                "carpeta de migraciones".to_owned(),
                "no hay migraciones: editar sql/schema/schema.sql y aplicar con pg-schema-diff",
                SCHEMA_GUIDE,
            );
        }
    }
    for entry in read_dir_sorted(&root().join("sql/schema")) {
        if entry.file_name().is_none_or(|name| name != "schema.sql") {
            violations.push(
                &rel(&entry),
                "archivo adicional en sql/schema/".to_owned(),
                "schema.sql es la única fuente del estado deseado",
                SCHEMA_GUIDE,
            );
        }
    }
    violations.assert_none("esquema declarativo");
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
                "metacomando de psql".to_owned(),
                "DDL plano: las pruebas lo ejecutan con batch_execute",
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
                    format!("usa `{banned}`"),
                    "las claves primarias nuevas son UUID PRIMARY KEY DEFAULT uuidv7()",
                    SCHEMA_GUIDE,
                );
            }
        }
        // Las claves compuestas de tablas de unión (`PRIMARY KEY (a, b)`) se admiten.
        if upper.contains("PRIMARY KEY")
            && !upper.contains("PRIMARY KEY (")
            && !upper.contains("UUID PRIMARY KEY DEFAULT UUIDV7()")
        {
            violations.push(
                &at,
                "clave primaria que no es `UUID PRIMARY KEY DEFAULT uuidv7()`".to_owned(),
                "PostgreSQL genera los IDs con uuidv7()",
                SCHEMA_GUIDE,
            );
        }
        let names_constraint = upper.starts_with("CONSTRAINT ");
        if contains_word(&upper, "REFERENCES") && !names_constraint {
            violations.push(
                &at,
                "clave foránea sin nombre explícito".to_owned(),
                "declarar `CONSTRAINT <nombre> FOREIGN KEY ...`: el adaptador traduce los conflictos por nombre",
                ERRORS_GUIDE,
            );
        }
        if contains_word(&upper, "UNIQUE")
            && !names_constraint
            && !upper.starts_with("CREATE UNIQUE INDEX")
        {
            violations.push(
                &at,
                "restricción UNIQUE sin nombre explícito".to_owned(),
                "declarar `CONSTRAINT <nombre> UNIQUE (...)`: el adaptador traduce los conflictos por nombre",
                ERRORS_GUIDE,
            );
        }
        if upper.starts_with("CREATE EXTENSION") && !upper.contains("WITH SCHEMA") {
            violations.push(
                &at,
                "extensión sin `WITH SCHEMA`".to_owned(),
                "instalar extensiones con esquema explícito y cualificar sus objetos",
                SCHEMA_GUIDE,
            );
        }
    }
    violations.assert_none("reglas del esquema");
}

/// Objeto del esquema con su módulo dueño (`-- Módulo: <nombre>` encima del `CREATE`).
#[derive(Debug, PartialEq)]
struct OwnedObject {
    name: String,
    owner: Option<String>,
    /// Las vistas son la interfaz pública SQL de su módulo; las tablas son privadas.
    view: bool,
    line: usize,
}

fn schema_objects(schema: &str) -> Vec<OwnedObject> {
    let mut objects = Vec::new();
    let mut owner = None;
    for (number, raw) in schema.lines().enumerate() {
        let line = raw.trim();
        if let Some(name) = line.strip_prefix("-- Módulo:") {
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
                format!("`{}` sin `-- Módulo: <nombre>` encima", object.name),
                "cada tabla pertenece a un módulo, que es el único que la lee y la escribe",
                CROSS_MODULE_GUIDE,
            ),
            Some(owner) => match modules.iter().find(|(name, _)| name == owner) {
                None => violations.push(
                    &at,
                    format!(
                        "`{}` pertenece a `{owner}`, que no es un módulo",
                        object.name
                    ),
                    "el dueño es un módulo de src/modules",
                    CROSS_MODULE_GUIDE,
                ),
                Some((_, true)) => violations.push(
                    &at,
                    format!("`{}` pertenece al módulo de proceso `{owner}`", object.name),
                    "un módulo de proceso no tiene tablas",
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
                "no corresponde a ningún módulo con tablas".to_owned(),
                "las consultas de un módulo van en sql/queries/<módulo>.sql",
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
                        "usa la tabla `{}` del módulo `{}`",
                        object.name,
                        object.owner.as_deref().unwrap_or_default()
                    ),
                    "un módulo solo lee y escribe sus tablas: los datos de otro se piden a su api.rs o, si hace falta un JOIN, a una vista pública suya",
                    CROSS_MODULE_GUIDE,
                );
            }
        }
    }
    violations.assert_none("tablas por módulo");
}

#[test]
fn schema_owners_are_parsed() {
    let schema = "-- Módulo: users\nCREATE TABLE users (\n    id UUID\n);\n\n\
                  CREATE TABLE orphan (id UUID);\n\
                  -- Módulo: products\n-- Comentario intermedio\nCREATE VIEW product_counts AS SELECT 1;\n";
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
                    "usa OFFSET".to_owned(),
                    "paginación keyset hacia delante, sin OFFSET",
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
                    "usa `NOT :has_after OR ...`".to_owned(),
                    "dos ramas UNION ALL condicionadas por :has_after: el OR degrada el plan genérico a un OFFSET",
                    PAGINATION_GUIDE,
                );
            }
        }
    }
    violations.assert_none("consultas de listado");
}

// ---------------------------------------------------------------------------------------------
// Recolección de referencias con syn
// ---------------------------------------------------------------------------------------------

/// Rutas (`use`, tipos, expresiones, atributos) e identificadores de macros, sin `#[cfg(test)]`.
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

/// Construcciones `...::Conflict { code, message }` fuera de `#[cfg(test)]`.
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
                // Un `const` también es texto fijo.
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

/// Llamadas a `transaction(...)` cuyos argumentos mencionan `metrics`.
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
// Utilidades
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct Violations(Vec<String>);

impl Violations {
    fn push(&mut self, at: &str, what: String, rule: &str, guide: &str) {
        self.0.push(format!(
            "- {at}: {what}.\n  Regla: {rule}.\n  Ver: {guide}."
        ));
    }

    fn assert_none(self, title: &str) {
        assert!(
            self.0.is_empty(),
            "Incumplimientos de AGENTS.md ({title}):\n{}\n\nCorregir el código; no relajar esta prueba sin acordarlo.",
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
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("no se pudo leer {}: {error}", rel(path)))
}

fn parse(path: &Path) -> syn::File {
    syn::parse_file(&read(path))
        .unwrap_or_else(|error| panic!("no se pudo analizar {}: {error}", rel(path)))
}

fn read_dir_sorted(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("no se pudo leer {}: {error}", rel(dir)))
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
    assert!(
        !modules.is_empty(),
        "no se encontraron módulos en src/modules"
    );
    modules
}

/// Directorios del repositorio, sin `target/`, `.git/` ni ocultos.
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

/// Archivos Rust que no son de pruebas.
fn production_files(dir: &Path) -> Vec<PathBuf> {
    files_with_extension(dir, "rs")
        .into_iter()
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name != "tests.rs" && !name.ends_with("_tests.rs")
        })
        .collect()
}

/// Líneas no vacías de una sección `[name]` de un TOML sencillo.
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
