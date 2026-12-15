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

| Path | What it is |
| --- | --- |
| [`template/`](template) | The golden path a new application starts from: a backend with identity, account deletion, MCP, the published contract and one owned resource (`notes`), and a blank Angular frontend. |
| [`reference/`](reference) | The reference application: every pattern of the stack, backend and frontend, with tests. Start with [its capabilities](reference/backend/docs/capabilities.md). |
| [`docs/new-application.md`](docs/new-application.md) | Create an application, add your resources, and find the reference for anything beyond an owned CRUD. |
| `new-app`, `dev`, `tooling/` | Creates an application, and runs it: the toolchain, PostgreSQL and a local Better Auth in Docker. |

## Start a product

You need Git, Bash, and Docker with the Compose plugin, on Linux or macOS (on Windows, WSL), and network access to GitHub. Nothing is published to crates.io or npm yet: applications pin the libraries by commit.

```sh
./new-app inventory
cd ../inventory
./dev doctor
```

Then give the agent the product goal, for example “Build an inventory app. Each signed-in user can manage their own items.” The application's `AGENTS.md` gives it the build order, the references and the completion checks. The application is its own Git repository; it pins the libraries and this repository's commit in `tooling/dependencies.lock`.

## Try the reference application

```sh
./dev reference up       # PostgreSQL, the local Better Auth, the API and Angular
./dev reference verify   # its contract and Playwright suite on a fresh database
./dev reference down
```

Open the loopback URL printed by `up`, then use **Create one** with a test address such as `developer@example.test`. The **MCP** page shows how to connect your agent to the running application; for that, `up` also publishes the API and the identity service on the loopback ports 3000 and 3001 (`WERNYX_REFERENCE_API_PORT` and `WERNYX_REFERENCE_AUTH_PORT` change them). `./dev template doctor|schema|generate` run on the template; `up` and `verify` need a frontend entry point, which each application adds.

## Commands

| Command | Result |
| --- | --- |
| `./dev prepare` / `./dev doctor` | Fetches the pinned libraries into `.wernyx/` and builds the tool image. `doctor` also validates Compose and reports tool versions. |
| `./dev schema` | Applies the desired schema to a disposable database and generates the Cornucopia crate. |
| `./dev generate` | Regenerates the SQL bindings, starts the API to capture its OpenAPI document, and generates the Angular client, list and form metadata. |
| `./dev up` | Starts the application with PostgreSQL and the local Better Auth, waits for readiness, and prints its URL. |
| `./dev status` / `./dev logs` | Shows the interactive stack or reads its logs. |
| `./dev exec <command>` | Runs a command in the active development container. |
| `./dev verify` | Checks the SQL bindings, Rust formatting, lint and tests (also against PostgreSQL), the live API contract, the generated Angular client, the Angular build, OpenSpec and the browser suite, on a fresh database. |
| `./dev down` | Stops the interactive stack and keeps its database volume. |

Compose projects derive from the workspace path, with separate projects for verification. Angular gets an automatically assigned loopback port; the database and the identity service stay inside the project (except for the reference application, whose API and identity service an agent reaches on loopback). Local Better Auth credentials are in memory, PostgreSQL uses its own volume, and verification logs and reports go to `artifacts/`.

`tooling/dependencies.lock` pins each dependency to an exact Git commit. The runner prefers a local clone with that commit in `WERNYX_LIBRARIES_DIR` (default: the parent directory), then fetches it from its remote. Work in progress in a local clone is never used: only the pinned commit.

The local database, identity provider and development proxy are development fixtures. Configure the product's identity provider, database and secrets for deployment.

## License

MIT; see [LICENSE](LICENSE). Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md).
