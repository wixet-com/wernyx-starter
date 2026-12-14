import { inject, isDevMode } from '@angular/core';
import { apiErrorContext } from '@wernyx/api';
import { WxAuthSession } from '@wernyx/auth';
import type { ErrorMonitoringConfig, ErrorReporter } from '@wernyx/monitoring';
import type { SentryReporterOptions } from './sentry-reporter';

/*
 * Build-time settings (wernyx-angular docs/monitoring.md):
 *
 *   ng build example --define WX_SENTRY_DSN="'https://key@o0.ingest.sentry.io/0'" --define WX_RELEASE="'1.4.0'"
 *
 * Without a DSN nothing is reported and the Sentry SDK is not even downloaded: it is a separate chunk
 * loaded with import(). `typeof` keeps an identifier that was not defined from throwing.
 */
declare const WX_SENTRY_DSN: string | undefined;
declare const WX_RELEASE: string | undefined;
declare const WX_ENVIRONMENT: string | undefined;

/** The Sentry settings this build was given, or null when it has no DSN. */
export function sentrySettings(): SentryReporterOptions | null {
  const dsn = typeof WX_SENTRY_DSN === 'string' ? WX_SENTRY_DSN : '';
  if (!dsn) return null;
  const release = typeof WX_RELEASE === 'string' && WX_RELEASE ? WX_RELEASE : undefined;
  const environment =
    typeof WX_ENVIRONMENT === 'string' && WX_ENVIRONMENT
      ? WX_ENVIRONMENT
      : isDevMode()
        ? 'development'
        : 'production';
  return { dsn, release, environment };
}

export function monitoringConfig(): ErrorMonitoringConfig {
  const auth = inject(WxAuthSession);
  const settings = sentrySettings();
  return {
    reporter: settings
      ? import('./sentry-reporter').then(({ sentryReporter }) => sentryReporter(settings))
      : null,
    // Code, status and request id of API errors, to find them in the API's logs.
    context: apiErrorContext,
    // Better Auth's user id (the token's `sub`): never the email or the name.
    user: () => auth.user()?.id ?? null,
  };
}

/** What main.ts needs from ./sentry-reporter, loaded only when the start-up fails. */
export interface SentryAdapter {
  sentryReporter(options: SentryReporterOptions): ErrorReporter;
}

/**
 * For main.ts, when the app does not start and `provideErrorMonitoring` never received the error
 * (`isErrorCaptured`): a provider that throws while the injector is created, for example in a
 * browser without an API the app needs. The user would only see a blank page. Reports the error
 * with the tag `error.phase: bootstrap`. Never throws.
 */
export async function reportBootstrapFailure(
  error: unknown,
  settings: SentryReporterOptions | null = sentrySettings(),
  load: () => Promise<SentryAdapter> = () => import('./sentry-reporter'),
): Promise<void> {
  if (!settings) return;
  try {
    const { sentryReporter } = await load();
    sentryReporter(settings).capture({
      error,
      source: 'uncaught',
      tags: { 'error.phase': 'bootstrap' },
    });
  } catch (failure) {
    console.error('The start-up error could not be reported.', failure);
  }
}
