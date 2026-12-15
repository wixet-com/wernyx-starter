/*
 * Better Auth for the end-to-end suite (started by playwright.config.ts) and for
 * `./dev reference up`: email and password plus the jwt plugin with EdDSA/Ed25519 and `name`/`email`
 * in the token, like the reference backend quickstart, and the OAuth server an MCP client needs
 * (reference/backend/docs/local-mcp.md). The database is in memory and the secret is new on every
 * start, so each run begins with no accounts and nothing is written to disk.
 *
 * FOR LOCAL DEVELOPMENT AND TESTS ONLY: any client can register, and the pages are minimal.
 */
import { randomBytes } from 'node:crypto';
import { createServer, type IncomingMessage, type ServerResponse } from 'node:http';
import {
  oauthProvider,
  oauthProviderAuthServerMetadata,
  oauthProviderOpenIdConfigMetadata,
} from '@better-auth/oauth-provider';
import { betterAuth } from 'better-auth';
import { memoryAdapter } from 'better-auth/adapters/memory';
import { toNodeHandler } from 'better-auth/node';
import { jwt } from 'better-auth/plugins';
import { AUTHORIZATION_PAGE } from './auth-pages.ts';

const port = Number(process.env['E2E_AUTH_PORT'] ?? 3101);
// Loopback unless the port is published from a container (reference/compose.yaml).
const host = process.env['E2E_AUTH_HOST'] ?? 'localhost';
const url = `http://localhost:${port}`;
/** The API's `MCP_RESOURCE_URL`: the audience of the tokens issued to MCP clients. */
const mcpResource = process.env['MCP_RESOURCE_URL'] ?? 'http://localhost:3100/mcp';

const auth = betterAuth({
  baseURL: url,
  secret: randomBytes(32).toString('base64'),
  database: memoryAdapter({
    user: [],
    session: [],
    account: [],
    verification: [],
    jwks: [],
    oauthClient: [],
    oauthClientAssertion: [],
    oauthClientResource: [],
    oauthResource: [],
    oauthConsent: [],
    oauthAccessToken: [],
    oauthRefreshToken: [],
  }),
  emailAndPassword: { enabled: true },
  plugins: [
    jwt({
      jwks: { keyPairConfig: { alg: 'EdDSA', crv: 'Ed25519' } },
      jwt: {
        issuer: url,
        audience: url,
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
});

type Handler = (request: IncomingMessage, response: ServerResponse) => unknown;

const page: Handler = (_request, response) => {
  response.writeHead(200, {
    'Content-Type': 'text/html; charset=utf-8',
    'Content-Security-Policy': "frame-ancestors 'none'",
    'Cache-Control': 'no-store',
  });
  response.end(AUTHORIZATION_PAGE);
};

/** Outside Better Auth's `/api/auth`: the discovery documents and the two pages. */
const routes: Record<string, Handler> = {
  '/.well-known/oauth-authorization-server': toNodeHandler(oauthProviderAuthServerMetadata(auth)),
  '/.well-known/openid-configuration': toNodeHandler(oauthProviderOpenIdConfigMetadata(auth)),
  '/login': page,
  '/consent': page,
};
const betterAuthHandler = toNodeHandler(auth);

createServer((request, response) => {
  const { pathname } = new URL(request.url ?? '/', url);
  void (routes[pathname] ?? betterAuthHandler)(request, response);
}).listen(port, host, () => {
  console.log(`Better Auth (in memory): ${url}`);
});
