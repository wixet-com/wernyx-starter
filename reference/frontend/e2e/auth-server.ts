/*
 * Better Auth for the end-to-end suite, started by playwright.config.ts: email and password plus
 * the jwt plugin with EdDSA/Ed25519 and `name`/`email` in the token, like the reference backend
 * quickstart. The database is in memory and the secret is new on every start, so each run begins
 * with no accounts and nothing is written to disk. For tests only.
 */
import { randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import { betterAuth } from 'better-auth';
import { memoryAdapter } from 'better-auth/adapters/memory';
import { toNodeHandler } from 'better-auth/node';
import { jwt } from 'better-auth/plugins';

const port = Number(process.env['E2E_AUTH_PORT'] ?? 3101);
const url = `http://localhost:${port}`;

const auth = betterAuth({
  baseURL: url,
  secret: randomBytes(32).toString('base64'),
  database: memoryAdapter({ user: [], session: [], account: [], verification: [], jwks: [] }),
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
  ],
});

createServer(toNodeHandler(auth)).listen(port, 'localhost', () => {
  console.log(`Better Auth (e2e, in memory): ${url}`);
});
