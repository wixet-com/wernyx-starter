import { randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import {
  oauthProvider,
  oauthProviderAuthServerMetadata,
  oauthProviderOpenIdConfigMetadata,
} from '@better-auth/oauth-provider';
import { betterAuth } from 'better-auth';
import { getMigrations } from 'better-auth/db/migration';
import { toNodeHandler } from 'better-auth/node';
import { jwt } from 'better-auth/plugins';
import pg from 'pg';
import { AUTHORIZATION_PAGE } from './pages.ts';

// Local development only: any agent can register. The application's
// browser requests arrive through its same-origin proxy; an agent on the host reaches the OAuth
// server directly (backend/docs/local-mcp.md).
const url = new URL(process.env['AUTH_URL'] ?? 'http://localhost:3001');
const mcpResource = process.env['MCP_RESOURCE_URL'] ?? 'http://localhost:3000/mcp';
const connectionString = process.env['AUTH_DATABASE_URL'];
if (!connectionString) throw new Error('AUTH_DATABASE_URL is required');

const database = new pg.Pool({ connectionString, connectionTimeoutMillis: 5000 });
database.on('error', () => {
  console.error('An idle Better Auth PostgreSQL connection closed unexpectedly.');
});
const authOptions = {
  baseURL: url.origin,
  database,
  emailAndPassword: { enabled: true },
  plugins: [
    jwt({
      jwks: { keyPairConfig: { alg: 'EdDSA', crv: 'Ed25519' } },
      jwt: {
        issuer: url.origin,
        audience: url.origin,
        expirationTime: '15m',
        definePayload: ({ user }) => ({ name: user.name, email: user.email }),
      },
    }),
    oauthProvider({
      loginPage: '/login',
      consentPage: '/consent',
      scopes: ['openid', 'profile', 'email', 'offline_access', 'mcp:read', 'mcp:write'],
      grantTypes: ['authorization_code', 'refresh_token'],
      resources: [{ identifier: mcpResource, allowedScopes: ['mcp:read', 'mcp:write'] }],
      clientRegistrationDefaultResources: [mcpResource],
      // Agents listen for the callback on a loopback port and do not send `application_type`.
      clientRegistrationDefaultApplicationType: 'infer',
      allowDynamicClientRegistration: true,
      allowUnauthenticatedClientRegistration: true,
      customAccessTokenClaims: ({ user }) => (user ? { name: user.name, email: user.email } : {}),
    }),
  ],
};

async function initializeAuth() {
  const startup = await database.connect();
  try {
    // Serialize startup migrations and keep the encryption secret with the auth database.
    await startup.query('SELECT pg_advisory_lock(1298192227)');
    await startup.query(`CREATE TABLE IF NOT EXISTS local_auth_config (
      singleton BOOLEAN PRIMARY KEY CHECK (singleton),
      secret TEXT NOT NULL
    )`);
    await startup.query(
      'INSERT INTO local_auth_config (singleton, secret) VALUES (TRUE, $1) ON CONFLICT DO NOTHING',
      [randomBytes(32).toString('base64')],
    );
    const { rows } = await startup.query('SELECT secret FROM local_auth_config WHERE singleton');
    const options = { ...authOptions, secret: rows[0].secret };
    const { runMigrations } = await getMigrations(options);
    await runMigrations();
    return betterAuth(options);
  } finally {
    // Closing this connection releases the advisory lock even when startup fails.
    startup.release(true);
  }
}

const auth = await initializeAuth();
const page = (_request, response) => {
  response.writeHead(200, {
    'Content-Type': 'text/html; charset=utf-8',
    'Content-Security-Policy': "frame-ancestors 'none'",
    'Cache-Control': 'no-store',
  });
  response.end(AUTHORIZATION_PAGE);
};
// Outside Better Auth's `/api/auth`: the discovery documents and the two pages.
const routes = {
  '/.well-known/oauth-authorization-server': toNodeHandler(oauthProviderAuthServerMetadata(auth)),
  '/.well-known/openid-configuration': toNodeHandler(oauthProviderOpenIdConfigMetadata(auth)),
  '/login': page,
  '/consent': page,
};
const betterAuthHandler = toNodeHandler(auth);

createServer((request, response) => {
  const { pathname } = new URL(request.url ?? '/', url);
  void (routes[pathname] ?? betterAuthHandler)(request, response);
}).listen(Number(url.port), process.env['AUTH_HOST'] ?? url.hostname);
