import { randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import {
  oauthProvider,
  oauthProviderAuthServerMetadata,
  oauthProviderOpenIdConfigMetadata,
} from '@better-auth/oauth-provider';
import { betterAuth } from 'better-auth';
import { memoryAdapter } from 'better-auth/adapters/memory';
import { toNodeHandler } from 'better-auth/node';
import { jwt } from 'better-auth/plugins';
import { AUTHORIZATION_PAGE } from './pages.ts';

// Local development only: accounts are in memory and any agent can register. The application's
// browser requests arrive through its same-origin proxy; an agent on the host reaches the OAuth
// server directly (backend/docs/local-mcp.md).
const url = new URL(process.env['AUTH_URL'] ?? 'http://localhost:3001');
const mcpResource = process.env['MCP_RESOURCE_URL'] ?? 'http://localhost:3000/mcp';
const tables = [
  ...['user', 'session', 'account', 'verification', 'jwks', 'oauthClient', 'oauthClientAssertion'],
  ...['oauthClientResource', 'oauthResource', 'oauthConsent', 'oauthAccessToken', 'oauthRefreshToken'],
];
const auth = betterAuth({
  baseURL: url.origin,
  secret: randomBytes(32).toString('base64'),
  database: memoryAdapter(Object.fromEntries(tables.map((table) => [table, []]))),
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
});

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
