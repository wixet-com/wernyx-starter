# Local OAuth and MCP Inspector

[← README](../README.md) · Prerequisite: [Quick start](quickstart.md)

The quickest way is `./dev reference up` from the wernyx-starter root, which already includes everything below: sign in to the application and follow its **MCP** page to connect your agent.

This guide extends the quick start's local Better Auth service to authorize MCP clients. You need the API, Better Auth, and the test account already set up. No changes to the Rust application or additional compilation features are needed.

The REST JWT from `/api/auth/token` **does not work with MCP**. The account is the same, but the client obtains an OAuth access token with audience `http://localhost:3000/mcp` and scopes `mcp:read` (and `mcp:write` for the tools that change data).

## 1. Check the API configuration

Keep these quick start variables; restart the API if you change them:

```sh
export AUTH_ISSUER='http://localhost:3001'
export AUTH_AUDIENCE='http://localhost:3001'
export AUTH_JWKS_URL='http://localhost:3001/api/auth/jwks'
export MCP_RESOURCE_URL='http://localhost:3000/mcp'
```

## 2. Add the OAuth server to Better Auth

Stop Better Auth with `Ctrl+C`. Run the following in its terminal. This replaces the local example configuration; back it up first if you have customized it. Keep `.env` and `auth.sqlite` to preserve the account and keys.

```sh
cd "$HOME/.local/share/wernyx-reference-auth"
npm install --save-exact @better-auth/oauth-provider@1.7.29

cat > auth.ts <<'EOF'
import { betterAuth } from "better-auth";
import { jwt } from "better-auth/plugins";
import { oauthProvider } from "@better-auth/oauth-provider";
import Database from "better-sqlite3";

const resource = "http://localhost:3000/mcp";
export const auth = betterAuth({
  baseURL: "http://localhost:3001",
  secret: process.env.BETTER_AUTH_SECRET,
  database: new Database("./auth.sqlite"),
  emailAndPassword: { enabled: true },
  plugins: [
    jwt({
      jwks: { keyPairConfig: { alg: "EdDSA", crv: "Ed25519" } },
      jwt: {
        issuer: "http://localhost:3001",
        audience: "http://localhost:3001",
        expirationTime: "15m",
        definePayload: ({ user }) => ({ name: user.name, email: user.email }),
      },
    }),
    oauthProvider({
      loginPage: "/login",
      consentPage: "/consent",
      scopes: ["openid", "profile", "email", "mcp:read", "mcp:write"],
      grantTypes: ["authorization_code", "refresh_token"],
      resources: [{ identifier: resource, allowedScopes: ["mcp:read", "mcp:write"] }],
      clientRegistrationDefaultResources: [resource],
      clientRegistrationDefaultApplicationType: "infer",
      // Loopback service only: allow MCP Inspector to register.
      allowDynamicClientRegistration: true,
      allowUnauthenticatedClientRegistration: true,
      allowInsecureRedirectUri: (url) =>
        ["http://localhost:6274", "http://127.0.0.1:6274"].includes(url.origin),
      customAccessTokenClaims: ({ user }) =>
        user ? { name: user.name, email: user.email } : {},
    }),
  ],
});
EOF

cat > server.ts <<'EOF'
import express from "express";
import { toNodeHandler } from "better-auth/node";
import {
  oauthProviderAuthServerMetadata,
  oauthProviderOpenIdConfigMetadata,
} from "@better-auth/oauth-provider";
import { auth } from "./auth.ts";

const app = express();
// Public OAuth client endpoints only: never login or consent.
app.use((req, res, next) => {
  const publicPaths = [
    "/.well-known/oauth-authorization-server", "/.well-known/openid-configuration",
    "/api/auth/jwks", "/api/auth/oauth2/register", "/api/auth/oauth2/token",
    "/api/auth/oauth2/revoke",
  ];
  if (publicPaths.includes(req.path)) {
    res.setHeader("Access-Control-Allow-Origin", "*");
    res.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");
    res.setHeader("Access-Control-Allow-Headers", "Content-Type, Authorization");
    if (req.method === "OPTIONS") { res.sendStatus(204); return; }
  }
  next();
});
app.get("/.well-known/oauth-authorization-server",
  toNodeHandler(oauthProviderAuthServerMetadata(auth)));
app.get("/.well-known/openid-configuration",
  toNodeHandler(oauthProviderOpenIdConfigMetadata(auth)));
app.all("/api/auth/{*any}", toNodeHandler(auth));

// Minimal local pages. Query values are never inserted as HTML.
app.get(["/login", "/consent"], (req, res) => {
  res.setHeader("Content-Security-Policy", "frame-ancestors 'none'");
  res.setHeader("Cache-Control", "no-store");
  res.type("html").send(`<!doctype html><html lang="en"><meta charset="utf-8">
    <title>Authorize local MCP</title>
    <h1 id="title"></h1><p id="details"></p>
    <form id="form">
      <div id="credentials">
        <label>Email <input id="email" type="email" autocomplete="username"></label>
        <label>Password <input id="password" type="password" autocomplete="current-password"></label>
      </div>
      <button id="submit">Continue</button>
    </form><button id="deny" hidden>Deny</button><p id="error" role="alert"></p>
    <script>
      const consent = location.pathname === '/consent';
      const query = location.search.slice(1);
      const params = new URLSearchParams(query);
      const el = (id) => document.getElementById(id);
      el('title').textContent = consent ? 'Authorize MCP access' : 'Sign in';
      el('credentials').hidden = consent;
      el('deny').hidden = !consent;
      el('submit').textContent = consent ? 'Allow' : 'Sign in';
      el('details').textContent = consent
        ? 'Client: ' + params.get('client_id') + '. Permissions: ' + params.get('scope')
          + '. Resource: ' + params.get('resource') : 'Use the account created in the quick start.';
      async function send(accept) {
        const path = consent ? '/oauth2/consent' : '/sign-in/email';
        const body = consent ? { accept, oauth_query: query }
          : { email: el('email').value, password: el('password').value, oauth_query: query };
        try {
          const response = await fetch('/api/auth' + path, {
            method: 'POST', headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(body),
          });
          const data = await response.json();
          if (!response.ok || !data.url) throw new Error('Unable to continue authorization');
          location.assign(data.url);
        } catch (error) { el('error').textContent = error.message; }
      }
      el('form').onsubmit = (event) => { event.preventDefault(); send(true); };
      el('deny').onclick = () => send(false);
    </script></html>`);
});
app.listen(3001, "localhost", () => console.log("Better Auth OAuth: http://localhost:3001"));
EOF

# Add OAuth tables only to the external Better Auth SQLite database.
npm run db:setup && npm run dev
```

The example keeps `/api/auth/token` for REST testing. **Do not use this recipe as a production OAuth server**: anonymous client registration is open and the pages are minimal. For a real deployment, review pre-registered clients or CIMD, the pages, and session JWT handling as described in the [core guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/mcp.md#authorization-server-with-better-auth).

## 3. Check discovery

With Better Auth and the API running:

```sh
curl --fail-with-body http://localhost:3001/.well-known/oauth-authorization-server
curl --fail-with-body http://localhost:3000/.well-known/oauth-protected-resource/mcp
# Without a token, expect 401 and WWW-Authenticate with the resource and mcp:read mcp:write.
curl -i -X POST http://localhost:3000/mcp -H 'Content-Type: application/json' -d '{}'
```

The first metadata response should advertise issuer `http://localhost:3001`, authorization/token/registration endpoints, and PKCE `S256`. The second should advertise resource `http://localhost:3000/mcp`, the same authorization server, and scopes `mcp:read` and `mcp:write`.

## 4. Connect MCP Inspector

```sh
npx --yes @modelcontextprotocol/inspector
```

1. Open the local URL printed by Inspector, including its access key. The UI uses port **6274** by default.
2. Select **Streamable HTTP**, URL **`http://localhost:3000/mcp`**, and **Proxy** mode so the API does not need browser CORS configuration.
3. Enter **`mcp:read mcp:write`** in the OAuth options (only `mcp:read` for a read-only session) if prompted. Let Inspector discover the endpoints and register its client, without a client secret. Do not paste the REST JWT.
4. Click **Connect** and follow OAuth: sign in with `ana@example.com` / `Solo-local-123456!` and click **Allow**. If Inspector provides a separate OAuth wizard, complete authorization and token acquisition before reconnecting.
5. The client must request **`resource=http://localhost:3000/mcp`** both during authorization and code exchange, using PKCE **S256**. If the advanced options ask for an audience/resource, enter that exact URL; the REST audience `http://localhost:3001` will not work.
6. In **Tools**, list tools and run **`whoami`** with `{}`. It should return the authenticated account's local user. `create_product` with `{"name": "Keyboard", "description": "Mechanical"}`, `list_products` with `{}`, and `update_product` with `{"id": "<the id>", "changes": {"name": "Keyboard TKL"}}` act on that user's products.

## Troubleshooting

- `401`: check that this is an **OAuth access token** with `typ: at+jwt`, `iss: http://localhost:3001`, `aud: http://localhost:3000/mcp`, and a user's `sub`.
- Opaque token: `resource` was missing from the flow.
- `403 insufficient_scope`: `mcp:read` is missing, or `mcp:write` for `update_profile`/`create_product`/`duplicate_product`/`update_product`/`delete_product`/`create_variant`/`update_variant`/`delete_variant`; reconnect requesting it.
- `403` for a new user: check `name` and `email` in the access token.
- Syntax error after copying: TypeScript blocks must not have backslashes before `;`, `]`, or parentheses.

Do not share tokens, cookies, or private keys in logs or screenshots. To restart, run `npm run dev` in the Better Auth directory; do not reinstall or repeat `db:setup` unless its schema changes.
