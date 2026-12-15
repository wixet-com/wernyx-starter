import { inject, provideZonelessChangeDetection, type ApplicationConfig } from '@angular/core';
import {
  provideRouter,
  withComponentInputBinding,
  withNavigationErrorHandler,
} from '@angular/router';
import {
  injectApiCacheReset,
  provideApiCredentials,
  provideApiErrorReporting,
  provideWxApi,
} from '@wernyx/api';
import { WxAuthSession, provideAuthNavigation, provideWxAuthSession } from '@wernyx/auth';
import { betterAuthAdapter } from '@wernyx/auth/better-auth';
import { injectErrorReport, provideErrorMonitoring } from '@wernyx/monitoring';
import { provideI18n, provideWxAuth, provideWxIcons, reloadOnStaleBuild } from '@wernyx/ui';
import {
  Bot,
  Copy,
  LogOut,
  Moon,
  Package,
  Pencil,
  Plus,
  Sun,
  Trash2,
  UserRound,
  UsersRound,
} from 'lucide';
import { routes } from './app.routes';
import { APP_EN, APP_ES } from './messages';
import { monitoringConfig } from './monitoring';

/*
 * Everything that connects the base to this app. For another API or sign-in provider, only this changes:
 *
 * - `provideWxApi`: HttpClient + TanStack Query. The orval-generated code requests `/api/...` and
 *   the interceptor sends it to `baseUrl` (here, the development proxy) with the session token.
 * - `provideWxAuthSession`: the session, with the provider's adapter. When the user changes, the cache is
 *   cleared before the new identity is published (nobody sees the previous user's data), and the other
 *   tabs are told (`crossTab`, on by default) so they do the same.
 * - `provideWxAuth`: the @wernyx/ui sign-in screen talks to the session through its port.
 * - `provideErrorMonitoring`: uncaught errors, and with `provideApiErrorReporting` the API failures
 *   the screens show (5xx…), go to Sentry when the build has a DSN (./monitoring.ts).
 */
export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    // After a deployment, a page whose chunk no longer exists is loaded again from the server.
    provideRouter(
      routes,
      withComponentInputBinding(),
      withNavigationErrorHandler(reloadOnStaleBuild()),
    ),
    provideI18n({ en: APP_EN, es: APP_ES }),
    // Icons the app uses by name (iconStart="plus"); the components' own icons ship with the library.
    provideWxIcons({
      bot: Bot,
      copy: Copy,
      'log-out': LogOut,
      moon: Moon,
      package: Package,
      pencil: Pencil,
      plus: Plus,
      sun: Sun,
      'trash-2': Trash2,
      user: UserRound,
      users: UsersRound,
    }),
    provideWxApi(),
    provideApiCredentials(() => inject(WxAuthSession)),
    provideWxAuthSession(() => ({
      adapter: betterAuthAdapter({ baseURL: `${location.origin}/auth` }),
      onIdentityChange: injectApiCacheReset(),
    })),
    provideAuthNavigation({ homePath: '/products' }),
    provideWxAuth(() => inject(WxAuthSession)),
    provideErrorMonitoring(monitoringConfig),
    provideApiErrorReporting(() => injectErrorReport()),
  ],
};
