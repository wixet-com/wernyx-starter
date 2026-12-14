import {
  captureException,
  init,
  setUser,
  type Breadcrumb,
  type BrowserOptions,
  type ErrorEvent,
} from '@sentry/browser';
import { withoutQuery, type ErrorReporter } from '@wernyx/monitoring';

export interface SentryReporterOptions {
  /** Project DSN. It is public: it only allows sending events. */
  readonly dsn: string;
  /** `production`, `staging`… */
  readonly environment?: string;
  /** Must match the release the source maps were uploaded with. */
  readonly release?: string;
  /** Share of errors sent, from 0 to 1. Defaults to 1. */
  readonly sampleRate?: number;
  /**
   * Same-origin path that forwards events to Sentry (for example `/monitoring`), so the CSP does not
   * need Sentry's host and ad blockers do not drop them. See wernyx-angular docs/monitoring.md.
   */
  readonly tunnel?: string;
}

/**
 * Integrations left out:
 * - `GlobalHandlers` and `BrowserApiErrors`: the app's `ErrorHandler` (with Angular's global listeners)
 *   already reports those errors; with them, each one would arrive twice.
 * - `Console`: console messages may carry personal data.
 */
const LEFT_OUT = new Set(['GlobalHandlers', 'BrowserApiErrors', 'Console']);

/**
 * Reporter for Sentry (sentry.io, or self-hosted Sentry or GlitchTip) with `@sentry/browser`.
 * Initialises the SDK: create a single one per app, with a dynamic `import()` so the SDK is not in
 * the initial bundle (./monitoring.ts).
 *
 * This file is the app's, not @wernyx/monitoring's: a new app copies it as is, privacy settings
 * included, and changing provider means replacing it. `e2e/monitoring.spec.ts` checks what it sends.
 */
export function sentryReporter(options: SentryReporterOptions): ErrorReporter {
  init(sentryOptions(options));
  return {
    capture: (report) => {
      captureException(report.error, {
        mechanism: { type: 'auto.wernyx.monitoring', handled: report.source === 'reported' },
        captureContext: {
          tags: { ...report.tags, 'error.source': report.source },
          ...(report.group ? { fingerprint: [...report.group] } : {}),
        },
      });
    },
    setUser: (id) => setUser(id === null ? null : { id }),
  };
}

/** The SDK options; exported for tests. */
export function sentryOptions(options: SentryReporterOptions): BrowserOptions {
  return {
    dsn: options.dsn,
    environment: options.environment,
    release: options.release,
    sampleRate: options.sampleRate ?? 1,
    tunnel: options.tunnel,
    // The SDK collects no user data, cookies, headers, bodies or query parameters; the user is only
    // the opaque id given by `setUser`. The scrubbers below are a second line for the URLs.
    dataCollection: {
      userInfo: false,
      cookies: false,
      httpHeaders: false,
      httpBodies: [],
      urlQueryParams: false,
    },
    integrations: (defaults) => defaults.filter((integration) => !LEFT_OUT.has(integration.name)),
    beforeBreadcrumb: scrubBreadcrumb,
    beforeSend: (event) => scrubEvent(event, globalThis.navigator?.userAgent),
  };
}

/** Drops console breadcrumbs and removes query strings from navigation and request URLs. */
export function scrubBreadcrumb(breadcrumb: Breadcrumb): Breadcrumb | null {
  if (breadcrumb.category === 'console') return null;
  const data = breadcrumb.data;
  if (!data) return breadcrumb;
  const scrubbed: Record<string, unknown> = { ...data };
  for (const key of ['url', 'from', 'to']) {
    const value = scrubbed[key];
    if (typeof value === 'string') scrubbed[key] = withoutQuery(value);
  }
  return { ...breadcrumb, data: scrubbed };
}

/**
 * Keeps only the page URL without its query and the user agent. With `httpHeaders: false` the SDK
 * sends no headers at all, so the user agent is added here: Sentry reads the browser and the
 * operating system from it.
 */
export function scrubEvent(event: ErrorEvent, userAgent?: string): ErrorEvent {
  const request = event.request ?? {};
  const agent = userAgent ?? request.headers?.['User-Agent'];
  if (request.url === undefined && agent === undefined) return event;
  return {
    ...event,
    request: {
      ...(request.url === undefined ? {} : { url: withoutQuery(request.url) }),
      ...(agent === undefined ? {} : { headers: { 'User-Agent': agent } }),
    },
  };
}
