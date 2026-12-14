import { randomUUID } from 'node:crypto';
import type { APIRequestContext } from '@playwright/test';
import { expect, test } from './fixtures';
import { SENTRY_SINK } from './stack';

/** The parts of a Sentry event these tests read. */
interface SentryEvent {
  readonly environment?: string;
  readonly exception?: {
    readonly values?: readonly {
      readonly value?: string;
      readonly mechanism?: { readonly handled?: boolean };
      readonly stacktrace?: { readonly frames?: readonly { readonly lineno?: number }[] };
    }[];
  };
  readonly tags?: Readonly<Record<string, string>>;
  readonly user?: Readonly<Record<string, unknown>>;
  readonly request?: { readonly url?: string; readonly headers?: Readonly<Record<string, string>> };
  readonly fingerprint?: readonly string[];
}

/** Waits until the Sentry stand-in has received an event that matches. */
async function sentryEvent(
  request: APIRequestContext,
  matches: (event: SentryEvent) => boolean,
): Promise<SentryEvent> {
  let found: SentryEvent | undefined;
  await expect
    .poll(
      async () => {
        const events: SentryEvent[] = await (await request.get(`${SENTRY_SINK}/events`)).json();
        found = events.find(matches);
        return found !== undefined;
      },
      { message: 'the event reaches Sentry' },
    )
    .toBe(true);
  if (!found) throw new Error('unreachable');
  return found;
}

test.skip(!SENTRY_SINK, 'needs the Sentry stand-in that pnpm e2e starts (not with E2E_BASE_URL)');

test('an uncaught error reaches Sentry with an opaque user and no personal data', async ({
  page,
  signedIn,
  failures,
  baseURL,
}) => {
  const marker = `probe-${randomUUID()}`;
  const secret = `Private${randomUUID().slice(0, 8)}`;
  failures.browser(new RegExp(marker));

  // A search with personal data in the URL, which also reaches the API's query string.
  await page.goto(`/users?f.last_name=${secret}`);
  await expect(page.locator('wx-data-table')).toBeVisible();
  await page.evaluate((message) => {
    setTimeout(() => {
      throw new Error(message);
    });
  }, marker);

  const event = await sentryEvent(page.request, (e) => e.exception?.values?.[0]?.value === marker);
  expect(event).toMatchObject({
    environment: 'e2e',
    tags: { 'error.source': 'uncaught' },
    request: { url: `${baseURL}/users` },
  });
  // The original error is sent, so its stack trace arrives (symbolicated with the uploaded source maps).
  const exception = event.exception?.values?.[0];
  expect(exception?.mechanism?.handled).toBe(false);
  expect(exception?.stacktrace?.frames?.length ?? 0).toBeGreaterThan(0);
  // The user agent, which gives Sentry the browser and the OS, and no other header.
  expect(Object.keys(event.request?.headers ?? {})).toEqual(['User-Agent']);
  expect(event.request?.headers?.['User-Agent']).toContain('Chrome');
  expect(Object.keys(event.user ?? {})).toEqual(['id']);
  const sent = JSON.stringify(event);
  expect(sent).not.toContain(secret);
  expect(sent).not.toContain(signedIn.email);
});

test('an API failure the screen shows is reported with its request id', async ({
  page,
  signedIn: _,
  failures,
}) => {
  const requestId = `req-${randomUUID()}`;
  failures.api(500, /^\/api\/products$/);
  await page.route(/\/api\/products(\?|$)/, (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({
          status: 500,
          contentType: 'application/json',
          headers: { 'x-request-id': requestId },
          body: JSON.stringify({ code: 'internal', message: 'Internal error' }),
        })
      : route.fallback(),
  );

  await page.reload();
  // The list retries, then shows its error: handled on screen, so only provideApiErrorReporting sees it.
  await expect(page.getByText('Could not load the products.')).toBeVisible();

  const event = await sentryEvent(page.request, (e) => e.tags?.['api.request_id'] === requestId);
  expect(event).toMatchObject({
    tags: { 'api.code': 'internal', 'api.status': '500', 'error.source': 'reported' },
    fingerprint: ['api-error', 'internal', '500'],
  });
});

/** Every event the Sentry stand-in has received. */
async function sentryEvents(request: APIRequestContext): Promise<SentryEvent[]> {
  return (await request.get(`${SENTRY_SINK}/events`)).json();
}

test('a start-up error Angular hands to the ErrorHandler is reported once', async ({
  page,
  failures,
}) => {
  // The page without its root element: Angular cannot create the root component, gives the error
  // to the ErrorHandler and then rejects; main.ts must not report it a second time.
  failures.browser(/did not match any elements/);
  await page.addInitScript(() => {
    new MutationObserver((_, observer) => {
      const root = document.querySelector('app-root');
      if (!root) return;
      root.remove();
      observer.disconnect();
    }).observe(document, { childList: true, subtree: true });
  });
  await page.goto('/');

  const isRootError = (e: SentryEvent) =>
    e.exception?.values?.[0]?.value?.includes('did not match any elements') ?? false;
  const event = await sentryEvent(page.request, isRootError);
  expect(event.tags).toEqual({ 'error.source': 'uncaught' });
  // Long enough for a second report from main.ts. `isErrorCaptured` prevents it; the Sentry SDK would
  // also drop an error object it already sent, but another provider might not.
  await page.waitForTimeout(2000);
  expect((await sentryEvents(page.request)).filter(isRootError)).toHaveLength(1);
});

test('an app that cannot even create its services reports why from main.ts', async ({
  page,
  failures,
}) => {
  // A browser whose BroadcastChannel is broken: WxAuthSession throws while the injector is created,
  // before the ErrorHandler exists. Only main.ts sees that error.
  const marker = `no-channel-${randomUUID()}`;
  failures.browser(new RegExp(marker));
  await page.addInitScript((message) => {
    Object.defineProperty(window, 'BroadcastChannel', {
      value: function BroadcastChannel() {
        throw new Error(message);
      },
    });
  }, marker);
  await page.goto('/');

  const event = await sentryEvent(page.request, (e) => e.exception?.values?.[0]?.value === marker);
  expect(event).toMatchObject({
    environment: 'e2e',
    tags: { 'error.phase': 'bootstrap', 'error.source': 'uncaught' },
  });
  expect(event.exception?.values?.[0]?.stacktrace?.frames?.length ?? 0).toBeGreaterThan(0);
});
