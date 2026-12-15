import { Component, computed, inject } from '@angular/core';
import { RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { WxAuthSession } from '@wernyx/auth';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxLanguageSwitch,
  WxLogo,
  WxNotification,
  WxTheme,
  WxToaster,
} from '@wernyx/ui';
import { injectMe } from '../api/endpoints/users/users';

/**
 * Frame of the signed-in screens: header, navigation and the active page. The name comes from the
 * app's user (`GET /me`, which creates it on first access); until it arrives, the provider's email.
 */
@Component({
  selector: 'app-shell',
  imports: [
    RouterLink,
    RouterLinkActive,
    RouterOutlet,
    TranslatePipe,
    WxButton,
    WxLanguageSwitch,
    WxLogo,
    WxNotification,
  ],
  template: `
    <header
      class="flex flex-wrap items-center justify-between gap-4 border-b border-border bg-surface px-4 py-3 sm:px-8"
    >
      <div class="flex flex-wrap items-center gap-6">
        <wx-logo product="example" />
        <nav class="flex flex-wrap gap-1" [attr.aria-label]="'app.navigation' | t">
          <a
            wxButton
            appearance="ghost"
            size="s"
            iconStart="package"
            routerLink="/products"
            routerLinkActive="bg-surface-muted"
            ariaCurrentWhenActive="page"
          >
            {{ 'app.productsNav' | t }}
          </a>
          <a
            wxButton
            appearance="ghost"
            size="s"
            iconStart="users"
            routerLink="/users"
            routerLinkActive="bg-surface-muted"
            ariaCurrentWhenActive="page"
          >
            {{ 'app.usersNav' | t }}
          </a>
          <a
            wxButton
            appearance="ghost"
            size="s"
            iconStart="user"
            routerLink="/account"
            routerLinkActive="bg-surface-muted"
            ariaCurrentWhenActive="page"
          >
            {{ 'app.accountNav' | t }}
          </a>
          <a
            wxButton
            appearance="ghost"
            size="s"
            iconStart="bot"
            routerLink="/mcp"
            routerLinkActive="bg-surface-muted"
            ariaCurrentWhenActive="page"
          >
            {{ 'app.mcpNav' | t }}
          </a>
        </nav>
      </div>
      <div class="flex flex-wrap items-center gap-2">
        <wx-language-switch />
        <button
          wxButton
          appearance="ghost"
          size="s"
          [iconStart]="theme.theme() === 'dark' ? 'sun' : 'moon'"
          [attr.aria-label]="'app.toggleTheme' | t"
          (click)="theme.toggle()"
        ></button>
        @if (displayName(); as name) {
          <span class="hidden text-sm text-fg-muted sm:inline">{{ name }}</span>
        }
        <button
          wxButton
          appearance="secondary"
          size="s"
          iconStart="log-out"
          [disabled]="auth.pending()"
          (click)="signOut()"
        >
          {{ 'app.signOut' | t }}
        </button>
      </div>
    </header>
    <main class="mx-auto grid max-w-6xl grid-cols-1 gap-8 px-4 py-8 sm:px-8">
      @if (notLinked()) {
        <wx-notification tone="warning" [heading]="'app.notLinked' | t">{{
          'api.errors.account_not_linked' | t
        }}</wx-notification>
      }
      <router-outlet />
    </main>
  `,
})
export class Shell {
  protected readonly auth = inject(WxAuthSession);
  protected readonly theme = inject(WxTheme);
  private readonly toaster = inject(WxToaster);
  private readonly i18n = inject(I18n);
  private readonly me = injectMe();

  /**
   * The provider signed the user in, but the API has no local account for that identity and could not
   * create one (`403 account_not_linked`, e.g. the profile has no name). Every protected screen would
   * fail the same way, so it is said once here.
   */
  protected readonly notLinked = computed(() => this.me.error()?.code === 'account_not_linked');

  protected readonly displayName = computed(() => {
    const user = this.me.data();
    const name = user ? `${user.first_name} ${user.last_name}`.trim() : '';
    return name || this.auth.user()?.email;
  });

  /** If the provider does not close the session, it stays open: warn instead of pretending to sign out. */
  protected async signOut(): Promise<void> {
    const result = await this.auth.signOut();
    if (!result.ok) this.toaster.error(this.i18n.t('app.signOutFailed'));
  }
}
