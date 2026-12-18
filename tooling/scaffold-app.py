"""Trim shared documentation and optionally remove the template's notes example."""

import json
from pathlib import Path
import re
import shutil
import sys

app = Path(sys.argv[1])
backend = app / "backend"
with_notes = sys.argv[2] == "1"
shared_docs = "../.wernyx/wernyx-starter/template/backend/docs/"


def rewrite(path, transform):
    path.write_text(transform(path.read_text()))


def replace(path, changes):
    def transform(text):
        for old, new in changes:
            if old not in text:
                raise ValueError(f"{path}: missing scaffold text {old!r}")
            text = text.replace(old, new)
        return text

    rewrite(path, transform)


rewrite(backend / "README.md", lambda text: text.replace("](docs/", f"]({shared_docs}"))
rewrite(backend / "AGENTS.md", lambda text: re.sub(r"(?<=`)docs/", shared_docs, text))
shutil.rmtree(backend / "docs")

if with_notes:
    sys.exit()

modules = backend / "src/modules"
bootstrap = backend / "src/bootstrap"
database = backend / "crates/database/src"
shutil.rmtree(modules / "notes")
for path in (
    modules / "note_integration_tests.rs",
    backend / "sql/queries/notes.sql",
    database / "queries/notes.rs",
):
    path.unlink()

replace(modules / "mod.rs", [
    ("pub mod notes;\n", ""),
    ("#[cfg(test)]\nmod note_integration_tests;\n\n", ""),
])
replace(database / "queries.rs", [("pub mod notes;\n", "")])
rewrite(backend / "sql/schema/schema.sql", lambda text: text.partition("\n-- Module: notes\n")[0])
replace(backend / "Cargo.toml", [("Notes of each user over REST and MCP.", "Application API over REST and MCP.")])
replace(backend / "src/main.rs", [
    ("    // - `.cursors()`: `CURSOR_HMAC_KEY`.\n", ""),
    ("            .cursors()\n", ""),
])
replace(backend / "AGENTS.md", [
    ("Components::new().database().cursors().auth()", "Components::new().database().auth().mcp()"),
    ("Resources<Database, Cursors, Auth>", "Resources<Database, (), Auth, Mcp>"),
    ("The application requires `CURSOR_HMAC_KEY`", "When adding `.cursors()`, configure `CURSOR_HMAC_KEY`"),
])
replace(bootstrap / "mod.rs", [
    ("components::{Auth, Cursors, Database, Mcp, Resources}",
     "components::{Auth, Database, Mcp, Resources}"),
    ("Resources<Database, Cursors, Auth, Mcp>", "Resources<Database, (), Auth, Mcp>"),
    ("    account, notes,\n    notes::infrastructure::PostgresNoteRepository,\n    users,\n", "    account, users,\n"),
    ("    pagination::CursorSigner,\n", ""),
    ("    let signer = resources.cursor_signer();\n", ""),
    ("    let note_repository = PostgresNoteRepository::new(pool);\n"
     "    let (router, tools) =\n"
     "        compose(user_repository.clone(), note_repository, signer, auth).into_parts();",
     "    let (router, tools) = compose(user_repository.clone(), auth).into_parts();"),
    ("    note_repository: PostgresNoteRepository,\n    signer: CursorSigner,\n", ""),
    ("    // `DELETE /me` deletes the data of every module that has it, in order, then the user. Several\n"
     "    // modules go as a tuple: `(notes::api::service(..), tasks::api::service(..))`.\n",
     "    // Replace the empty tuple with the owned data services when adding resource modules.\n"),
    ("        notes::api::service(note_repository.clone(), signer.clone()),\n", "        (),\n"),
    ("        .merge(notes::router::endpoints(note_repository, signer, auth))\n", ""),
    ("    users::router::endpoints(user_repository, auth.clone())\n        .merge(account)",
     "    users::router::endpoints(user_repository, auth).merge(account)"),
])
replace(bootstrap / "contract_tests.rs", [
    ("    pagination::CursorSigner,\n", ""),
    ("use crate::modules::{\n"
     "    notes::infrastructure::PostgresNoteRepository,\n"
     "    users::{\n"
     "        api::AppUser,\n"
     "        infrastructure::{PostgresUserRepository, UserMetrics},\n"
     "    },\n"
     "};", "use crate::modules::users::{\n"
     "    api::AppUser,\n"
     "    infrastructure::{PostgresUserRepository, UserMetrics},\n"
     "};"),
    ("        PostgresUserRepository::new(pool.clone(), metrics),\n"
     "        PostgresNoteRepository::new(pool),\n"
     "        CursorSigner::from_key([0; 32]),\n", "        PostgresUserRepository::new(pool, metrics),\n"),
])
replace(modules / "column_limits_tests.rs", [
    ('const STORED_IN: &[(&str, &str)] = &[\n'
     '    ("NoteCreateRequest.title", "notes.title"),\n'
     '    ("NoteCreateRequest.body", "notes.body"),\n'
     '    ("NoteUpdateRequest.title", "notes.title"),\n'
     '    ("NoteUpdateRequest.body", "notes.body"),\n'
     '];', 'const STORED_IN: &[(&str, &str)] = &[];'),
])
replace(modules / "query_plan_tests.rs", [
    ('    ensure!(!queries.is_empty(), "No list_* queries found");',
     '    if queries.is_empty() {\n        return Ok(());\n    }'),
    ("                 INSERT INTO notes (user_id, title, body)\n"
     "                 SELECT u.id, 'note ' || g, ''\n"
     "                 FROM (SELECT id FROM users ORDER BY id LIMIT 20) u, generate_series(1, 2500) g;\n"
     "                 ANALYZE users; ANALYZE notes;", "                 ANALYZE users;"),
])

contract = backend / "contract"


def keep_used_schemas(text):
    document = json.loads(text)
    document["info"]["description"] = "Application API over REST and MCP."
    document["paths"] = {path: operations for path, operations in document["paths"].items()
                         if path not in ("/notes", "/notes/{id}")}
    schemas = document["components"]["schemas"]
    used = set()
    pending = re.findall(r'#/components/schemas/([^"]+)', json.dumps(document["paths"]))
    while pending:
        schema = pending.pop()
        if schema not in used:
            used.add(schema)
            pending.extend(re.findall(r'#/components/schemas/([^"]+)', json.dumps(schemas[schema])))
    document["components"]["schemas"] = {key: value for key, value in schemas.items() if key in used}
    return json.dumps(document, indent=2, ensure_ascii=False) + "\n"


rewrite(contract / "openapi.json", keep_used_schemas)
rewrite(contract / "mcp-tools.json", lambda text: json.dumps(
    [tool for tool in json.loads(text) if tool["name"] == "whoami"], indent=2, ensure_ascii=False,
) + "\n")
replace(app / "AGENTS.md", [
    (" and one example resource (`notes`)", ""),
    ("add the product's resources next to `notes` as the guide shows, then remove `notes`",
     "add the product's resources as the guide shows, using the starter's notes module as a reference"),
    (", `backend/src/modules/notes/`,", ""),
])
rewrite(backend / "README.md", lambda text: "\n".join(
    line for line in text.split("\n") if not line.startswith("- **Notes**")
).replace("OpenAPI, signed cursor pagination and", "OpenAPI and"))
