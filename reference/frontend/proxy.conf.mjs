/*
 * Development proxy (`pnpm start`): the browser only talks to the Angular server, so no CORS is
 * needed and the Better Auth cookies stay on the same origin as the app.
 *
 * - /api/*  → the reference backend (API_URL, default http://localhost:3000), without the /api prefix.
 * - /auth/* → Better Auth (AUTH_URL, default http://localhost:3001) at /api/auth/*.
 *
 * Better Auth rejects requests whose Origin is not in `trustedOrigins`. The local server only
 * trusts its own URL, so the Origin is rewritten here. THIS IS FOR DEVELOPMENT ONLY: in
 * production, Better Auth must list the app's real origin in `trustedOrigins` (or be served on
 * the same origin). See docs/development.md.
 */
const api = process.env.API_URL ?? 'http://localhost:3000';
const auth = process.env.AUTH_URL ?? 'http://localhost:3001';

export default {
  '/api': {
    target: api,
    changeOrigin: true,
    pathRewrite: { '^/api': '' },
  },
  '/auth': {
    target: auth,
    changeOrigin: true,
    pathRewrite: { '^/auth': '/api/auth' },
    headers: { origin: new URL(auth).origin },
  },
};
