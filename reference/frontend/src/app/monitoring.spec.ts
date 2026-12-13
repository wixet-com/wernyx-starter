import type { ErrorReport } from '@wernyx/monitoring';
import { describe, expect, it, vi } from 'vitest';
import { reportBootstrapFailure, sentrySettings, type SentryAdapter } from './monitoring';

/** An adapter that keeps what it is given, instead of the Sentry SDK. */
function fakeAdapter() {
  const reports: ErrorReport[] = [];
  const sentryReporter = vi.fn<SentryAdapter['sentryReporter']>(() => ({
    capture: (report) => reports.push(report),
    setUser: () => undefined,
  }));
  return { reports, sentryReporter, load: () => Promise.resolve({ sentryReporter }) };
}

describe('reportBootstrapFailure', () => {
  it('reports the start-up error with its phase', async () => {
    const adapter = fakeAdapter();
    const error = new Error('no root element');
    const settings = { dsn: 'https://key@example.test/1', release: 'abc' };
    await reportBootstrapFailure(error, settings, adapter.load);
    expect(adapter.sentryReporter).toHaveBeenCalledWith(settings);
    expect(adapter.reports).toEqual([
      { error, source: 'uncaught', tags: { 'error.phase': 'bootstrap' } },
    ]);
  });

  it('does nothing without a DSN, and never throws', async () => {
    const adapter = fakeAdapter();
    expect(sentrySettings()).toBeNull();
    await reportBootstrapFailure(new Error('x'), undefined, adapter.load);
    expect(adapter.sentryReporter).not.toHaveBeenCalled();

    const log = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const blocked = () => Promise.reject(new Error('blocked by the network'));
    await expect(
      reportBootstrapFailure(new Error('x'), { dsn: 'x' }, blocked),
    ).resolves.toBeUndefined();
    expect(log).toHaveBeenCalledWith(
      'The start-up error could not be reported.',
      expect.any(Error),
    );
    log.mockRestore();
  });
});
