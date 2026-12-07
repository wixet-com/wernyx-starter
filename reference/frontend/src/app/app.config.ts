import { inject, provideZonelessChangeDetection, type ApplicationConfig } from '@angular/core';
import { provideRouter, withComponentInputBinding, withNavigationErrorHandler } from '@angular/router';
import { injectApiCacheReset, provideApiCredentials, provideWixetApi } from '@wixet/api';
import { WixetAuth, provideAuthNavigation, provideWixetAuth } from '@wixet/auth';
import { betterAuthAdapter } from '@wixet/auth/better-auth';
import { provideI18n, provideWxAuth, provideWxIcons, reloadOnStaleBuild } from '@wixet/ui';
import { LogOut, Moon, Package, Pencil, Plus, Sun, Trash2, UserRound, UsersRound } from 'lucide';
import { routes } from './app.routes';
import { APP_EN, APP_ES } from './messages';

/*
 * Everything that connects the base to this app. For another API or sign-in provider, only this changes:
 *
 * - `provideWixetApi`: HttpClient + TanStack Query. The orval-generated code requests `/api/...` and
 *   the interceptor sends it to `baseUrl` (here, the development proxy) with the session token.
 * - `provideWixetAuth`: the session, with the provider's adapter. When the user changes, the cache is
 *   cleared before the new identity is published (nobody sees the previous user's data), and the other
 *   tabs are told (`crossTab`, on by default) so they do the same.
 * - `provideWxAuth`: the @wixet/ui sign-in screen talks to the session through its port.
 */
export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    // After a deployment, a page whose chunk no longer exists is loaded again from the server.
    provideRouter(routes, withComponentInputBinding(), withNavigationErrorHandler(reloadOnStaleBuild())),
    provideI18n({ en: APP_EN, es: APP_ES }),
    // Icons the app uses by name (iconStart="plus"); the components' own icons ship with the library.
    provideWxIcons({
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
    provideWixetApi(),
    provideApiCredentials(() => inject(WixetAuth)),
    provideWixetAuth(() => ({
      adapter: betterAuthAdapter({ baseURL: `${location.origin}/auth` }),
      onIdentityChange: injectApiCacheReset(),
    })),
    provideAuthNavigation({ homePath: '/products' }),
    provideWxAuth(() => inject(WixetAuth)),
  ],
};
