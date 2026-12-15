# Quick start

[← README](../README.md) · Next: [OAuth and MCP](local-mcp.md)

Once the application has its frontend entry point (`frontend/src/main.ts`), or if it has no `frontend/`, the quickest way to run it is `./dev up` from the application root: it starts PostgreSQL, a local Better Auth, the API and the frontend in Docker Compose and prints the URL. This guide runs the API natively instead, without a frontend.

Run commands from the backend directory (the one with `Cargo.toml`) in Bash or Zsh. You need Docker running, Rust/Cargo (edition 2024), Git, OpenSSL, and Go to install `pg-schema-diff` if you do not have it. You do not need PostgreSQL or `psql` installed locally, or to regenerate Cornucopia: generated queries are already in the repository.

The API downloads JWT keys at startup: it needs a reachable Better Auth service even to try the health probes. Step 4 includes a local service if you do not have an issuer.

## 1. Prepare dependencies (once)

`./dev prepare`, run from the application root (the wernyx-starter root in the harness), fetches `wernyx` and `wernyx-resource`, crates of the Wernyx workspace, into `.wernyx/wernyx` at the commit pinned in `tooling/dependencies.lock`. The backend uses them as `path` dependencies (`../.wernyx/wernyx/crates/wernyx` and `../.wernyx/wernyx/crates/wernyx-resource`).

```sh
(cd .. && ./dev prepare)   # wernyx-starter: (cd ../.. && ./dev prepare)

if ! command -v pg-schema-diff >/dev/null 2>&1; then
  go install github.com/stripe/pg-schema-diff/cmd/pg-schema-diff@v1.0.9
  export PATH="$(go env GOPATH)/bin:$PATH"
fi
```

## 2. Start PostgreSQL 18

Host port **55418** → container port **5432**, bound to loopback only, to avoid conflicts with an existing PostgreSQL server. These credentials are for local development only.

```sh
docker run -d --name wernyx-app-template-pg18 \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=wernyx_app_template \
  -p 127.0.0.1:55418:5432 \
  -v wernyx-app-template-pg18-data:/var/lib/postgresql \
  --health-cmd='pg_isready -h 127.0.0.1 -U postgres -d wernyx_app_template' \
  --health-interval=2s --health-timeout=3s --health-retries=30 \
  postgres:18

# Wait for the final server (not the temporary initdb server).
for attempt in $(seq 1 60); do
  [ "$(docker inspect -f '{{.State.Health.Status}}' wernyx-app-template-pg18)" = healthy ] && break
  sleep 1
done
test "$(docker inspect -f '{{.State.Health.Status}}' wernyx-app-template-pg18)" = healthy
```

If the last check fails, inspect `docker logs wernyx-app-template-pg18` before continuing. If port 55418 is taken, change it in both `-p` and `DATABASE_URL`.

## 3. Configure and apply the schema

Use the **same terminal**. The cursor key is stored outside the repository so it can be reused after restarts; it is not an access token.

```sh
export DATABASE_URL='postgres://postgres:postgres@127.0.0.1:55418/wernyx_app_template?sslmode=disable'
mkdir -p "$HOME/.config/wernyx-app-template"
if [ ! -f "$HOME/.config/wernyx-app-template/cursor-hmac-key" ]; then
  (umask 077; openssl rand -base64 32 > "$HOME/.config/wernyx-app-template/cursor-hmac-key")
fi
export CURSOR_HMAC_KEY="$(cat "$HOME/.config/wernyx-app-template/cursor-hmac-key")"

pg-schema-diff plan --from-dsn "$DATABASE_URL" --to-dir sql/schema
```

Review the plan, then apply it **only to this local database**:

```sh
pg-schema-diff apply --from-dsn "$DATABASE_URL" --to-dir sql/schema --allow-hazards INDEX_BUILD
# This should show an empty plan after applying.
pg-schema-diff plan --from-dsn "$DATABASE_URL" --to-dir sql/schema
```

There are no migrations or tables to create manually: `sql/schema/schema.sql` is the source of truth. Do not authorize other hazards without reviewing them, especially `DELETES_DATA`. See [Database schema](ai/database-schema.md).

## 4. Local Better Auth (if you do not have an issuer)

You need **Node.js 24 LTS and npm**. This recipe runs email/password authentication and JWT on `localhost:3001`, without a frontend or external provider. It uses SQLite in its own directory: **it does not modify this API's PostgreSQL tables**. This is for local development only.

In **another terminal**, create a project outside the repository (use a new directory; the following `cat` commands write its files):

```sh
mkdir -p "$HOME/.local/share/wernyx-app-template-auth"
cd "$HOME/.local/share/wernyx-app-template-auth"
npm init -y
npm pkg set type=module
npm install --save-exact better-auth@1.7.29 better-sqlite3 express@5
npm install --save-dev --save-exact auth@1.7.29 tsx typescript

# Keep this across restarts: it encrypts JWT private keys, among other things.
if [ ! -f .env ]; then
  (umask 077; printf 'BETTER_AUTH_SECRET=%s\n' "$(openssl rand -base64 32)" > .env)
fi

cat > auth.ts <<'EOF'
import { betterAuth } from "better-auth";
import { jwt } from "better-auth/plugins";
import Database from "better-sqlite3";

export const auth = betterAuth({
  baseURL: "http://localhost:3001",
  secret: process.env.BETTER_AUTH_SECRET,
  database: new Database("./auth.sqlite"),
  emailAndPassword: { enabled: true },
  plugins: [jwt({
    jwks: { keyPairConfig: { alg: "EdDSA", crv: "Ed25519" } },
    jwt: {
      issuer: "http://localhost:3001",
      audience: "http://localhost:3001",
      expirationTime: "15m",
      definePayload: ({ user }) => ({ name: user.name, email: user.email }),
    },
  })],
});
EOF

cat > server.ts <<'EOF'
import express from "express";
import { toNodeHandler } from "better-auth/node";
import { auth } from "./auth.ts";

const app = express();
app.all("/api/auth/{*any}", toNodeHandler(auth));
app.listen(3001, "localhost", () => {
  console.log("Better Auth: http://localhost:3001");
});
EOF

npm pkg set 'scripts.dev=node --env-file=.env --import tsx server.ts'
npm pkg set 'scripts.db:setup=node --env-file=.env node_modules/auth/dist/index.mjs migrate --config ./auth.ts --yes'
npm run db:setup && npm run dev
```

`db:setup` creates only the **external Better Auth service's** tables in `auth.sqlite`; it is not a Rust application migration. Keep `.env`, `auth.sqlite`, and `package-lock.json` (secrets and sessions stay out of Git). If `better-sqlite3` needs compiling on your platform, install Python 3 and C/C++ build tools.

In the API terminal, check that JWKS responds:

```sh
curl --fail-with-body http://localhost:3001/api/auth/jwks
```

It should return a `keys` object containing an `OKP` / `Ed25519` key.

## 5. Start the API

Back in the backend directory, in the terminal with `DATABASE_URL` and `CURSOR_HMAC_KEY`:

```sh
export AUTH_PROVIDER='better-auth-jwt'
export AUTH_ISSUER='http://localhost:3001'
export AUTH_AUDIENCE='http://localhost:3001'
export AUTH_JWKS_URL='http://localhost:3001/api/auth/jwks'
export MCP_RESOURCE_URL='http://localhost:3000/mcp'
export WERNYX_RUNTIME=http
export PORT=3000
export LOG_FORMAT=text

cargo run --no-default-features --features auth-better-auth-jwt
```

With another issuer, issuer and audience must match its values exactly. The API **does not load `.env` automatically**. See [Configuration](configuration.md) for more options.

In another terminal, check connectivity and the specification:

```sh
curl --fail-with-body http://localhost:3000/health/ready
curl --fail-with-body http://localhost:3000/openapi.json
```

Every other route needs a user (`401` without a token).

## 6. Create an account and try protected routes

With both services running, use another terminal. Node.js extracts the token without installing `jq`. The cookie is stored in a private file outside the repository:

```sh
mkdir -p "$HOME/.local/share/wernyx-app-template-auth"
export AUTH_COOKIE_JAR="$HOME/.local/share/wernyx-app-template-auth/session.cookies"
(umask 077; touch "$AUTH_COOKIE_JAR")

# First time only: create the Better Auth account.
curl --fail-with-body -X POST http://localhost:3001/api/auth/sign-up/email \
  -H 'Content-Type: application/json' -H 'Origin: http://localhost:3001' \
  -d '{"name":"Ana Local","email":"ana@example.com","password":"Solo-local-123456!"}'

# Sign in (also use this for subsequent sessions).
curl --fail-with-body -c "$AUTH_COOKIE_JAR" \
  -X POST http://localhost:3001/api/auth/sign-in/email \
  -H 'Content-Type: application/json' -H 'Origin: http://localhost:3001' \
  -d '{"email":"ana@example.com","password":"Solo-local-123456!"}'

# Get a plugin JWT (do not use the cookie as a Bearer token).
ACCESS_TOKEN=$(curl --fail-with-body -b "$AUTH_COOKIE_JAR" \
  http://localhost:3001/api/auth/token | \
  node -e 'let s=""; for await (const c of process.stdin) s+=c; const {token}=JSON.parse(s); if (!token) process.exit(1); process.stdout.write(token);')
export ACCESS_TOKEN

curl --fail-with-body -H "Authorization: Bearer $ACCESS_TOKEN" http://localhost:3000/me
curl --fail-with-body -X POST http://localhost:3000/notes \
  -H "Authorization: Bearer $ACCESS_TOKEN" -H 'Content-Type: application/json' \
  -d '{"title":"Groceries","body":"Milk"}'
curl --fail-with-body -H "Authorization: Bearer $ACCESS_TOKEN" http://localhost:3000/notes
```

`/me` provisions the local user from verified `sub`, `name`, and `email` claims. JWTs last 15 minutes: renew by repeating `/api/auth/token`; if the session has expired, sign in again first. This password is only for a disposable local account.

**REST is now working.** For the note operations and account deletion, see [Using the API](api.md). For MCP, continue with [Local OAuth and MCP Inspector](local-mcp.md): it uses the same account but a different token type and audience.

## Stop and restart

Stop the API and Better Auth with `Ctrl+C`, and PostgreSQL with:

```sh
docker stop wernyx-app-template-pg18
```

Next time, **do not repeat `docker run`**:

```sh
docker start wernyx-app-template-pg18
```

Data remains in `wernyx-app-template-pg18-data`. Wait until the container is `healthy`, repeat the exports in steps 3 and 5, and run `cargo run`. No need to apply the schema again unless it changes. If you installed `pg-schema-diff` with Go, add `$(go env GOPATH)/bin` to `PATH` or configure it in your shell.

Before starting the API, start Better Auth in another terminal, without reinstalling or repeating `db:setup`:

```sh
cd "$HOME/.local/share/wernyx-app-template-auth"
npm run dev
```

Port 55418 is also the default for `just test-postgres`. If you keep this container running, use `just test-postgres 55419`.
