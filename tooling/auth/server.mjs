import { randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import { betterAuth } from 'better-auth';
import { memoryAdapter } from 'better-auth/adapters/memory';
import { toNodeHandler } from 'better-auth/node';
import { jwt } from 'better-auth/plugins';

// Local development only. Browser requests reach this service through the same-origin proxy.
const url = new URL(process.env['AUTH_URL'] ?? 'http://127.0.0.1:3001');
const auth = betterAuth({
  baseURL: url.origin,
  secret: randomBytes(32).toString('base64'),
  database: memoryAdapter({ user: [], session: [], account: [], verification: [], jwks: [] }),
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
  ],
});

createServer(toNodeHandler(auth)).listen(Number(url.port), url.hostname);
