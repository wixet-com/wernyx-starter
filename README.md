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

The runner uses [your local toolchain](#use-your-own-toolchain) by default. To run the application and toolchain in containers, add `--docker` to the `./dev` command.

### Full application: API and Angular

```text
Build an application with the Wernyx stack.

Product: a workshop inventory. Each signed-in user manages their own tools, with a name, a
category, a location and a purchase date. They can search by name, filter by category, and
mark a tool as lent, to whom and since when.

1. Clone https://github.com/wixet-com/wernyx-starter.git here and, inside it, run
   ./new-app --no-interactive --frontend --postgres --better-auth workshop-inventory. It creates the project next to the clone.
2. Work only in ../workshop-inventory. Read its AGENTS.md and follow it from start to finish.
3. Build the API and the Angular screens for the product.
4. Finish when ./dev verify --fixtures passes. Then run ./dev up and give me the URL, what I can try in it,
   how to connect my agent to its MCP server, and anything you left out.
```

### API only: REST and MCP, without a frontend

```text
Build an API with the Wernyx stack, without a frontend.

Product: a workshop inventory. Each signed-in user manages their own tools, with a name, a
category, a location and a purchase date. They can search by name, filter by category, and
mark a tool as lent, to whom and since when.

1. Clone https://github.com/wixet-com/wernyx-starter.git here and, inside it, run
   ./new-app --no-interactive --postgres --better-auth workshop-api. It creates the project next to the clone.
2. Work only in ../workshop-api. Read its AGENTS.md and follow it from start to finish.
3. Build the REST operations and their MCP tools for the product.
4. Finish when ./dev verify --fixtures passes. Then run ./dev up and give me the API URL, curl examples for
   each operation using ./dev token, how to connect my agent to its MCP server, and anything you
   left out.
```

Either way you get your own Git repository, with sign-in, data isolated by user, a PostgreSQL schema, an OpenAPI contract, MCP tools, tests and a CI workflow. To keep going, open the agent in that folder and ask for the next change.

## Create a project

```sh
git clone https://github.com/wixet-com/wernyx-starter.git
cd wernyx-starter
./new-app inventory
cd ../inventory
./dev doctor
```

With a terminal, `new-app` asks about each option. Enter keeps its default. Flags preselect options. Pass `--no-interactive` for scripts and use the flags to specify the project you want. Without a terminal, the generator also uses the flags and defaults without prompting. Run `./new-app --help` for the syntax, including the optional destination. The generator needs Bash, Git and Python 3.

| Option | Default | Flag to select it |
| --- | --- | --- |
| Frontend | API only | `--frontend` adds Angular. `--api-only` explicitly selects the API. |
| Application toolchain | On the host | `--docker` runs the application and its toolchain in Docker. |
| Application database | Your PostgreSQL | `--postgres` runs a local PostgreSQL with its own volume. |
| Identity provider | Your provider | `--better-auth` runs local Better Auth with a separate PostgreSQL and volume. |
| Notes example | Identity and account endpoints with MCP | `--notes` adds the sample owned resource, its SQL, contract entries and tests. |
| OpenSpec | Off | `--openspec` adds the OpenSpec files and workflow. |

The PostgreSQL and Better Auth options use Docker independently of the application toolchain. With the defaults, configure `DATABASE_URL` for your development database, provision its schema from `backend/sql/schema/schema.sql`, and export `AUTH_PROVIDER` and its settings before `./dev up`. The generated README links to the provider settings. With local Better Auth, `./dev token` prints a token for the running application.

```sh
./new-app --no-interactive inventory-api
./new-app --no-interactive --postgres --better-auth --notes inventory-demo
./new-app --no-interactive --frontend --docker --postgres --better-auth --notes --openspec inventory-full
```

The generated `.wernyx-profile` records the toolchain and local services. Use `./dev up --docker` or `./dev up --native` to override the toolchain for one run. `./dev verify` on a native generated project runs Rust checks without Docker. `./dev verify --fixtures` runs the full integration suite against disposable services. The generated CI uses disposable services and a containerized toolchain. To run `./dev schema` or `./dev generate` without a local database container, set `WERNYX_SCHEMA_DATABASE_URL` to an already provisioned development database.

### Shared tooling

Generated projects keep their code, SQL, contracts, tests, CI and a small `dev` launcher. The launcher fetches the starter and any Angular libraries pinned in `tooling/dependencies.lock` into the ignored `.wernyx/` directory. Cargo fetches `wernyx` and `wernyx-resource` from the revision declared in `backend/Cargo.toml` and recorded in `backend/Cargo.lock`. Dockerfiles, Compose configuration, the Better Auth fixture and the backend guides are read from the pinned starter instead of being copied into application source.

- [ ] Prioritize publishing the `@wernyx/*` Angular packages so the template and reference can declare them in `package.json` and pin their resolution in `pnpm-lock.yaml`. Once both builds and their checks pass with the published packages, remove the Angular checkout from the tooling lock and runner.

You can keep shared Git clones in `${XDG_DATA_HOME:-$HOME/.local/share}/wernyx/libraries/` or point `WERNYX_LIBRARIES_DIR` at a directory containing them. The launcher uses a local clone if it contains the pinned commit, and otherwise fetches the exact commit from the remote. A local installation can serve several projects while each project chooses its own version.

### Install or update the shared tooling

The installer stores the starter checkout under `${XDG_DATA_HOME:-$HOME/.local/share}/wernyx/libraries/` and creates `$HOME/.local/bin/wernyx-new`. It runs as your user, requires Git and Bash, and leaves shell startup files alone. Run the same installer again to advance the checkout to the latest upstream `main`. Updates preserve existing application pins. The installer asks you to resolve local changes or a branch that has diverged before updating.

```sh
curl --proto '=https' --tlsv1.2 -fsS \
  https://raw.githubusercontent.com/wixet-com/wernyx-starter/main/install.sh | sh
```

To inspect the installer before running it, download it to a file:

```sh
curl --proto '=https' --tlsv1.2 -fsSLo wernyx-install.sh \
  https://raw.githubusercontent.com/wixet-com/wernyx-starter/main/install.sh
sh wernyx-install.sh
```

From a checkout, run `sh install.sh`. With `$HOME/.local/bin` on your `PATH`, run `wernyx-new` from the directory where you want to create the project. You can also call the launcher by absolute path. Set `WERNYX_BIN_DIR` to an absolute path if you keep user commands in a different directory.

```sh
wernyx-new inventory
wernyx-new --no-interactive --frontend --postgres --better-auth inventory-demo
```

In the new project, run `./dev doctor` to check the requirements for the profile you selected.

## What is here

| Path | What it is |
| --- | --- |
| [`template/`](template) | The golden path a new application starts from: a backend with identity, account deletion, MCP, the published contract and one owned resource (`notes`), and a minimal Angular frontend. |
| [`reference/`](reference) | The reference application: every pattern of the stack, backend and frontend, with tests. Start with [its capabilities](reference/backend/docs/capabilities.md). |
| [`docs/new-application.md`](docs/new-application.md) | Create an application, add resources, and find reference patterns. The guide also covers an [optional workspace layout for larger applications](docs/new-application.md#5-optional-workspace-layout-for-larger-applications). |
| `new-app`, `dev`, `tooling/` | Creates an application, and runs it: the toolchain, PostgreSQL and a local Better Auth in Docker. |
| [`install.sh`](install.sh) | Installs or updates the shared starter checkout and the user-local project generator. |

## Try the reference application

```sh
./dev reference up       # PostgreSQL, the local Better Auth, the API and Angular
./dev reference verify   # its contract and Playwright suite on a fresh database
./dev reference down
```

Open the loopback URL printed by `up`, then use **Create one** with a test address such as `developer@example.test`. The **MCP** page shows how to connect your agent to the running application; its API and identity service use the loopback ports 3000 and 3001 (`WERNYX_API_PORT` and `WERNYX_AUTH_PORT` change them). Use `./dev reference up --docker` for the containerized application. Run `./dev template up` to try the template's initial page.

## Commands

| Command | Result |
| --- | --- |
| `./dev prepare` / `./dev doctor` | Fetches the starter and any Angular checkout into `.wernyx/`. With `--docker`, it also prepares the tool image. `doctor` validates Compose and reports tool versions. |
| `./dev schema` | Applies the desired schema to a disposable database, generates the Cornucopia crate and adds new dependencies to `backend/Cargo.lock`. |
| `./dev generate` | Does the same as `schema`, then regenerates the OpenAPI document and the MCP tools in `backend/contract/`<!-- frontend -->, and the Angular client, list and form metadata<!-- /frontend -->. Run it after changing the API or `backend/Cargo.toml`. |
| `./dev up` | Starts the application on the host with PostgreSQL and Better Auth in Docker. Add `--docker` to run the application in Docker too. Prints the URLs once the services are ready. |
| `./dev status` / `./dev logs` | Shows the interactive stack or reads its logs. |
| `./dev exec <command>` | Runs a command on the host in native mode or in the active workspace container in Docker mode. |
| `./dev token [email]` | Prints an API token for a local test user of the running application, which it creates the first time. |
| `./dev verify` | Checks the SQL bindings, Rust formatting, lint and tests (also against PostgreSQL), and the live API contract on a fresh database.<!-- frontend --> It also checks the generated Angular client, the Angular build and the browser suite.<!-- /frontend --><!-- openspec --> It validates OpenSpec changes and specifications.<!-- /openspec --> |
| `./dev down` | Stops the interactive stack and keeps both database volumes. With `--volumes`, it deletes both volumes. |
| `./dev clean data\|auth\|all` | Stops the interactive stack and deletes the application data volume, the Better Auth volume or both. |

Without a frontend (`./new-app --api-only`), they skip Angular and the browser suite. <!-- frontend-only -->

### Use your own toolchain

By default, the API<!-- frontend --> and Angular<!-- /frontend --> run on your machine, while Docker runs PostgreSQL and the local Better Auth.

```sh
./dev doctor          # checks the local toolchain
./dev up              # starts the application on the host
./dev up --docker     # switches to the workspace container
```

Run `./dev up` again to switch back to native mode. If an earlier runner setup added `WERNYX_NATIVE` to your shell profile, you can remove it. Use `--docker` with commands such as `./dev doctor --docker` and `./dev verify --docker`. Commands such as `status`, `logs`, `exec` and `token` follow the active workspace. `./dev down` works in both modes.

`tooling/Dockerfile` lists the tools and versions. In native mode, the API<!-- frontend --> and Angular<!-- /frontend --> run in the background and write their logs to `artifacts/`. Use `./dev logs -f` to follow the log. Both modes use the same database volumes. Switching modes can rebuild the backend.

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

Use the address exactly as printed. MCP checks the host and port. Accounts and agent authorizations survive restarts of the local Better Auth service.

### How it runs

Compose projects derive from the workspace path, with separate projects for verification. The API and the identity service are published on two loopback ports that also derive from that path, so they do not change between runs and several applications can run at once; if one is taken, set `WERNYX_API_PORT` and `WERNYX_AUTH_PORT`. In native mode, the next ports are for the application's PostgreSQL<!-- frontend --> and Angular<!-- /frontend --> (`WERNYX_DB_PORT`<!-- frontend -->, `WERNYX_APP_PORT`<!-- /frontend -->). <!-- frontend -->Otherwise, Angular gets an automatically assigned one. <!-- /frontend -->Better Auth's PostgreSQL is internal to Compose. Verification logs and reports go to `artifacts/`.

The application and Better Auth use separate PostgreSQL volumes. Better Auth's volume stores accounts, sessions, OAuth authorizations and signing keys. Accounts from the earlier in-memory fixture need to be registered again. Choose which local data to delete before running `./dev up` again.

```sh
./dev clean data  # Application data
./dev clean auth  # Better Auth accounts, sessions and keys
./dev clean all   # Both volumes
```

Cleaning only `auth` leaves application records on disk. A newly registered account gets a new identity, even with the same email, so it cannot access records owned by its old identity.

`tooling/dependencies.lock` pins the starter and Angular checkouts to exact Git commits. The runner prefers a local clone with that commit in `WERNYX_LIBRARIES_DIR` (default: the parent directory), then fetches it from its remote. Work in progress in a local clone is never used: only the pinned commit.

The local database, identity provider and development proxy are development fixtures. Configure the product's identity provider, database and secrets for deployment.

## License

MIT; see [LICENSE](LICENSE). Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md).
