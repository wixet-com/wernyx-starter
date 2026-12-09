/** Ports of the stack that `pnpm e2e` starts (playwright.config.ts), shared with the tests. */
export const E2E_PORTS = { app: 4300, api: 3100, auth: 3101, sentry: 3102 } as const;

/**
 * The Sentry stand-in (e2e/sentry-sink.ts) the app reports to, or null with E2E_BASE_URL: an app
 * that is already running reports wherever its build says.
 */
export const SENTRY_SINK = process.env['E2E_BASE_URL']
  ? null
  : `http://localhost:${E2E_PORTS.sentry}`;
