<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)"
            srcset="https://raw.githubusercontent.com/wixet-com/wernyx/main/assets/icon-dark.svg">
    <source media="(prefers-color-scheme: light)"
            srcset="https://raw.githubusercontent.com/wixet-com/wernyx/main/assets/icon-light.svg">
    <img alt="Wernyx"
         src="https://raw.githubusercontent.com/wixet-com/wernyx/main/assets/icon-light.svg"
         width="120">
  </picture>
</p>

<h1 align="center">wernyx-starter</h1>

The harness for building applications on Wernyx: Rust backends on its libraries [`wernyx` and `wernyx-resource`](https://github.com/wixet-com/wernyx) and Angular frontends on [`wernyx-angular`](https://github.com/wixet-com/wernyx-angular). Give it to an agent with the product goal; [AGENTS.md](AGENTS.md) tells it where everything is and how to work.

## Build your app with an agent

Open your coding agent (Claude Code, Codex, OpenCode…) in an empty folder, paste one of these prompts, and replace the **Product** paragraph with your idea. The agent creates the project, builds it, tests it and leaves it running.

If you already have the toolchain installed, you can [use yours](#use-your-own-toolchain): run `export WERNYX_NATIVE=1` before opening the agent.

### Full application: API and Angular

```text
Build an application with the Wernyx stack.

Product: a workshop inventory. Each signed-in user manages their own tools, with a name, a
category, a location and a purchase date. They can search by name, filter by category, and
mark a tool as lent, to whom and since when.

1. Clone https://github.com/wixet-com/wernyx-starter.git here and, inside it, run
   ./new-app workshop-inventory. It creates the project next to the clone.
2. Work only in ../workshop-inventory. Read its AGENTS.md and follow it from start to finish.
3. Build the API and the Angular screens for the product, and remove the example resource (notes).
4. Finish when ./dev verify passes. Then run ./dev up and give me the URL, what I can try in it,
   how to connect my agent to its MCP server, and anything you left out.
```

### API only: REST and MCP, without a frontend

```text
Build an API with the Wernyx stack, without a frontend.

Product: a workshop inventory. Each signed-in user manages their own tools, with a name, a
category, a location and a purchase date. They can search by name, filter by category, and
mark a tool as lent, to whom and since when.

1. Clone https://github.com/wixet-com/wernyx-starter.git here and, inside it, run
   ./new-app --api-only workshop-api. It creates the project next to the clone.
2. Work only in ../workshop-api. Read its AGENTS.md and follow it from start to finish.
3. Build the REST operations and their MCP tools for the product, and remove the example
   resource (notes).
4. Finish when ./dev verify passes. Then run ./dev up and give me the API URL, curl examples for
   each operation using ./dev token, how to connect my agent to its MCP server, and anything you
   left out.
```

Either way you get your own Git repository, with sign-in, data isolated by user, a PostgreSQL schema, an OpenAPI contract, MCP tools, tests and a CI workflow. To keep going, open the agent in that folder and ask for the next change.

### Or create the project yourself

```sh
git clone https://github.com/wixet-com/wernyx-starter.git
cd wernyx-starter
./new-app inventory              # or: ./new-app --api-only inventory
cd ../inventory
./dev doctor
```

An API-only project runs as it is, with the example resource. `./dev token` prints a token for a local test user, and an agent can [connect to its MCP server](#connect-an-agent-mcp):

```sh
./dev up                         # prints the API's URL; its contract is at /openapi.json
curl -H "Authorization: Bearer $(./dev token)" <API URL>/notes
```

A full application starts with `./dev up` and shows its name on the initial Angular page. Nothing is published to crates.io or npm yet: `tooling/dependencies.lock` pins the libraries and this repository by commit.

### Opt in to OpenSpec

OpenSpec is disabled by default. From the wernyx-starter checkout, pass `--openspec` before the application name to create the `openspec/` directory and include the OpenSpec workflow in the generated instructions.

```sh
./new-app --openspec inventory-spec
./new-app --api-only --openspec inventory-api-spec
```

`./dev verify` validates OpenSpec changes and specifications once you add them. With `WERNYX_NATIVE=1`, OpenSpec projects require the OpenSpec CLI on your machine.

## What is here

| Path | What it is |
| --- | --- |
| [`template/`](template) | The golden path a new application starts from: a backend with identity, account deletion, MCP, the published contract and one owned resource (`notes`), and a minimal Angular frontend. |
| [`reference/`](reference) | The reference application: every pattern of the stack, backend and frontend, with tests. Start with [its capabilities](reference/backend/docs/capabilities.md). |
| [`docs/new-application.md`](docs/new-application.md) | Create an application, add your resources, and find the reference for anything beyond an owned CRUD. |
| `new-app`, `dev`, `tooling/` | Creates an application, and runs it: the toolchain, PostgreSQL and a local Better Auth in Docker. |

## Try the reference application

```sh
./dev reference up       # PostgreSQL, the local Better Auth, the API and Angular
./dev reference verify   # its contract and Playwright suite on a fresh database
./dev reference down
```

Open the loopback URL printed by `up`, then use **Create one** with a test address such as `developer@example.test`. The **MCP** page shows how to connect your agent to the running application; its API and identity service use the loopback ports 3000 and 3001 (`WERNYX_API_PORT` and `WERNYX_AUTH_PORT` change them). [`WERNYX_NATIVE=1`](#use-your-own-toolchain) works here too. Run `./dev template up` to try the template's initial page.

## Commands

| Command | Result |
| --- | --- |
| `./dev prepare` / `./dev doctor` | Fetches the pinned libraries into `.wernyx/` and builds the tool image. `doctor` also validates Compose and reports tool versions. |
| `./dev schema` | Applies the desired schema to a disposable database, generates the Cornucopia crate and adds new dependencies to `backend/Cargo.lock`. |
| `./dev generate` | Does the same as `schema`, then regenerates the OpenAPI document and the MCP tools in `backend/contract/`<!-- frontend -->, and the Angular client, list and form metadata<!-- /frontend -->. Run it after changing the API or `backend/Cargo.toml`. |
| `./dev up` | Starts the application with PostgreSQL and the local Better Auth, waits for readiness, and prints its URLs. |
| `./dev status` / `./dev logs` | Shows the interactive stack or reads its logs. |
| `./dev exec <command>` | Runs a command in the active development container. |
| `./dev token [email]` | Prints an API token for a local test user of the running application, which it creates the first time. |
| `./dev verify` | Checks the SQL bindings, Rust formatting, lint and tests (also against PostgreSQL), and the live API contract on a fresh database.<!-- frontend --> It also checks the generated Angular client, the Angular build and the browser suite.<!-- /frontend --><!-- openspec --> It validates OpenSpec changes and specifications.<!-- /openspec --> |
| `./dev down` | Stops the interactive stack and keeps its database; with `--volumes`, it deletes the database too. |

Without a frontend (`./new-app --api-only`), they skip Angular and the browser suite. <!-- frontend-only -->

### Use your own toolchain

With `WERNYX_NATIVE=1`, the same commands run on your machine, and Docker only runs PostgreSQL and the local Better Auth:

```sh
export WERNYX_NATIVE=1           # in your shell profile, to always work this way
./dev doctor                     # says which tools are missing
./dev up
```

`tooling/Dockerfile` has the versions of the tools and how to install them. `up` leaves the API<!-- frontend --> and Angular<!-- /frontend --> running in the background, with the log in `artifacts/` (`./dev logs -f` follows it); run it again to restart with your changes. Both ways use the same database, and changing from one to the other rebuilds the backend.

### Connect an agent (MCP)

The application is also an MCP server. `./dev up` prints its address; with the application running, add it to your agent:

```sh
# Claude Code
claude mcp add --transport http my-app <MCP URL>
claude mcp login my-app

# Codex (it opens the browser by itself)
codex mcp add my-app --url <MCP URL>

# OpenCode
opencode mcp add my-app --url <MCP URL>
opencode mcp auth my-app
```

The browser asks you to sign in and to authorize the agent, which then works with the data of that account. Sign in with<!-- frontend --> an account created in the application or, without a frontend, with<!-- /frontend --> the test user that `./dev up` prints, the same one `./dev token` uses.

Use the address exactly as printed: MCP rejects any other host or port. Accounts and authorizations are in memory: after a restart, the accounts are new, without their earlier data, and the agent has to sign in again.

### How it runs

Compose projects derive from the workspace path, with separate projects for verification. The API and the identity service are published on two loopback ports that also derive from that path, so they do not change between runs and several applications can run at once; if one is taken, set `WERNYX_API_PORT` and `WERNYX_AUTH_PORT`. With `WERNYX_NATIVE=1`, the next ports are for PostgreSQL<!-- frontend --> and Angular<!-- /frontend --> (`WERNYX_DB_PORT`<!-- frontend -->, `WERNYX_APP_PORT`<!-- /frontend -->). <!-- frontend -->Otherwise, Angular gets an automatically assigned one. <!-- /frontend -->The database is only published with `WERNYX_NATIVE=1`. Local Better Auth credentials are in memory, PostgreSQL uses its own volume, and verification logs and reports go to `artifacts/`.

`tooling/dependencies.lock` pins each dependency to an exact Git commit. The runner prefers a local clone with that commit in `WERNYX_LIBRARIES_DIR` (default: the parent directory), then fetches it from its remote. Work in progress in a local clone is never used: only the pinned commit.

The local database, identity provider and development proxy are development fixtures. Configure the product's identity provider, database and secrets for deployment.

## License

MIT; see [LICENSE](LICENSE). Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md).
