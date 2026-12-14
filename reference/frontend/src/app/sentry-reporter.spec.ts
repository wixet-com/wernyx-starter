import type { BrowserOptions, ErrorEvent } from '@sentry/browser';
import { describe, expect, it, vi } from 'vitest';

type Integration = Extract<NonNullable<BrowserOptions['integrations']>, unknown[]>[number];

const sdk = vi.hoisted(() => ({ init: vi.fn(), captureException: vi.fn(), setUser: vi.fn() }));
vi.mock('@sentry/browser', () => sdk);

import { scrubBreadcrumb, scrubEvent, sentryOptions, sentryReporter } from './sentry-reporter';

describe('sentryReporter', () => {
  it('initialises the SDK and sends each report with its tags, source and handled flag', () => {
    const reporter = sentryReporter({
      dsn: 'https://key@example.test/1',
      environment: 'production',
      release: 'abc',
    });
    expect(sdk.init).toHaveBeenCalledWith(
      expect.objectContaining({
        dsn: 'https://key@example.test/1',
        environment: 'production',
        release: 'abc',
      }),
    );

    const error = new Error('boom');
    reporter.capture({ error, source: 'uncaught', tags: { 'api.code': 'internal' } });
    expect(sdk.captureException).toHaveBeenCalledWith(error, {
      mechanism: { type: 'auto.wernyx.monitoring', handled: false },
      captureContext: { tags: { 'api.code': 'internal', 'error.source': 'uncaught' } },
    });

    expect(sdk.init.mock.calls[0]?.[0]).toMatchObject({
      dataCollection: {
        userInfo: false,
        cookies: false,
        httpHeaders: false,
        httpBodies: [],
        urlQueryParams: false,
      },
    });

    reporter.capture({
      error,
      source: 'reported',
      tags: {},
      group: ['api-error', 'internal', '500'],
    });
    expect(sdk.captureException).toHaveBeenLastCalledWith(error, {
      mechanism: { type: 'auto.wernyx.monitoring', handled: true },
      captureContext: {
        tags: { 'error.source': 'reported' },
        fingerprint: ['api-error', 'internal', '500'],
      },
    });

    reporter.setUser('u1');
    reporter.setUser(null);
    expect(sdk.setUser.mock.calls).toEqual([[{ id: 'u1' }], [null]]);
  });

  it('leaves out the integrations that would duplicate errors or read the console', () => {
    const integrations = sentryOptions({ dsn: 'x' }).integrations;
    const names = [
      'GlobalHandlers',
      'BrowserApiErrors',
      'Console',
      'Breadcrumbs',
      'Dedupe',
      'LinkedErrors',
    ];
    const kept =
      typeof integrations === 'function'
        ? integrations(names.map((name): Integration => ({ name })))
        : [];
    expect(kept.map((integration) => integration.name)).toEqual([
      'Breadcrumbs',
      'Dedupe',
      'LinkedErrors',
    ]);
  });
});

describe('scrubbing', () => {
  it('drops console breadcrumbs and cleans navigation and request URLs', () => {
    expect(scrubBreadcrumb({ category: 'console', message: 'ana@example.com' })).toBeNull();
    expect(
      scrubBreadcrumb({
        category: 'navigation',
        data: { from: '/users?f.first_name=Ana', to: '/users/1' },
      }),
    ).toEqual({
      category: 'navigation',
      data: { from: '/users', to: '/users/1' },
    });
    expect(
      scrubBreadcrumb({
        category: 'fetch',
        data: { url: '/api/users?first_name=Ana', status_code: 200 },
      }),
    ).toEqual({
      category: 'fetch',
      data: { url: '/api/users', status_code: 200 },
    });
    expect(scrubBreadcrumb({ category: 'ui.click', message: 'button.primary' })).toEqual({
      category: 'ui.click',
      message: 'button.primary',
    });
  });

  it('keeps only the page path and the user agent of the request', () => {
    const event: ErrorEvent = {
      type: undefined,
      request: {
        url: 'https://app.test/users?f.last_name=Garcia',
        query_string: 'f.last_name=Garcia',
        cookies: { session: 'secret' },
        headers: { 'User-Agent': 'Firefox', Referer: 'https://app.test/users?f.first_name=Ana' },
      },
    };
    expect(scrubEvent(event).request).toEqual({
      url: 'https://app.test/users',
      headers: { 'User-Agent': 'Firefox' },
    });
    expect(scrubEvent({ type: undefined, request: { url: '/users?q=Ana' } }, 'Chrome')).toEqual({
      type: undefined,
      request: { url: '/users', headers: { 'User-Agent': 'Chrome' } },
    });
    expect(scrubEvent({ type: undefined })).toEqual({ type: undefined });
  });
});
