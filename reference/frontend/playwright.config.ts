import { randomBytes } from 'node:crypto';
import { resolve } from 'node:path';
import { defineConfig, devices } from '@playwright/test';
import { E2E_PORTS } from './e2e/stack';

/*
 * End-to-end suite (`pnpm e2e`): the reference app against the real reference backend and Better Auth.
 *
 * By default it starts its own stack on ports that do not clash with `pnpm start`:
 *
 * - Better Auth (e2e/auth-server.ts) on 3101, in memory: every run starts with no accounts;
 * - the reference backend (`cargo run` in E2E_API_DIR, default ../backend) on 3100, against
 *   DATABASE_URL, whose schema must already be applied (its docs/quickstart.md, steps 2 and 3);
 * - a stand-in for Sentry's ingest (e2e/sentry-sink.ts) on 3102;
 * - the app (`ng serve`) on 4300, with the development proxy pointed at both and a Sentry DSN
 *   pointed at the stand-in, so the tests see what error monitoring sends.
 *
 * With E2E_BASE_URL it starts nothing and tests an app that is already running (for example
 * `pnpm start` with its own services). See docs/development.md.
 */

const external = process.env['E2E_BASE_URL'];
const ci = !!process.env['CI'];
const port = E2E_PORTS;
const authUrl = `http://localhost:${port.auth}`;
const apiUrl = `http://localhost:${port.api}`;

function apiEnvironment(): Record<string, string> {
  const database = process.env['DATABASE_URL'];
  if (!database) {
    throw new Error(
      'pnpm e2e needs DATABASE_URL (the reference backend database with its schema applied), or E2E_BASE_URL.',
    );
  }
  return {
    DATABASE_URL: database,
    // Signs list cursors; a new one per run is enough here.
    CURSOR_HMAC_KEY: process.env['CURSOR_HMAC_KEY'] ?? randomBytes(32).toString('base64'),
    AUTH_PROVIDER: 'better-auth-jwt',
    AUTH_ISSUER: authUrl,
    AUTH_AUDIENCE: authUrl,
    AUTH_JWKS_URL: `${authUrl}/api/auth/jwks`,
    MCP_RESOURCE_URL: `${apiUrl}/mcp`,
    WERNYX_RUNTIME: 'http',
    PORT: String(port.api),
    LOG_FORMAT: 'text',
  };
}

export default defineConfig({
  testDir: 'e2e',
  outputDir: 'test-results',
  forbidOnly: ci,
  retries: ci ? 1 : 0,
  reporter: ci ? [['github'], ['html', { open: 'never' }]] : [['list']],
  timeout: 60_000,
  expect: { timeout: 15_000 },
  use: {
    baseURL: external ?? `http://localhost:${port.app}`,
    // The tests read the English texts.
    locale: 'en-US',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
  // Started in this order: the API downloads the JWKS from Better Auth when it starts.
  webServer: external
    ? []
    : [
        {
          command: 'node e2e/auth-server.ts',
          url: `${authUrl}/api/auth/jwks`,
          env: { E2E_AUTH_PORT: String(port.auth), MCP_RESOURCE_URL: `${apiUrl}/mcp` },
          reuseExistingServer: false,
          stdout: 'pipe',
        },
        {
          command: 'cargo run --quiet --no-default-features --features auth-better-auth-jwt',
          cwd: resolve(process.env['E2E_API_DIR'] ?? '../backend'),
          url: `${apiUrl}/health/ready`,
          env: apiEnvironment(),
          // The first build of the API takes minutes.
          timeout: 15 * 60_000,
          reuseExistingServer: false,
        },
        {
          command: 'node e2e/sentry-sink.ts',
          url: `http://localhost:${port.sentry}/events`,
          env: { E2E_SENTRY_PORT: String(port.sentry) },
          reuseExistingServer: false,
        },
        {
          command: [
            `pnpm exec ng serve --port ${port.app}`,
            `--define "WX_SENTRY_DSN='http://e2e@localhost:${port.sentry}/1'"`,
            `--define "WX_ENVIRONMENT='e2e'"`,
          ].join(' '),
          url: `http://localhost:${port.app}`,
          env: { API_URL: apiUrl, AUTH_URL: authUrl },
          timeout: 5 * 60_000,
          reuseExistingServer: false,
        },
      ],
});
