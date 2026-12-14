import { Component, computed, inject } from '@angular/core';
import { I18n, TranslatePipe, WxAuthLayout, WxSignIn } from '@wernyx/ui';

/**
 * Sign-in screen: only the look (frame, brand and texts). Steps and errors belong to `<wx-sign-in>`
 * and the session to `WxAuthSession`; after signing in, `provideAuthNavigation` goes back to `returnUrl`.
 */
@Component({
  selector: 'app-login',
  imports: [TranslatePipe, WxAuthLayout, WxSignIn],
  template: `
    <wx-auth-layout
      product="example"
      [headline]="'auth.brand.headline' | t"
      [features]="features()"
    >
      <wx-sign-in />
      <ng-container wxAuthFooter>© Wixet · {{ 'auth.footer' | t }}</ng-container>
    </wx-auth-layout>
  `,
})
export class LoginPage {
  private readonly i18n = inject(I18n);
  protected readonly features = computed(() => [
    this.i18n.t('auth.brand.contract'),
    this.i18n.t('auth.brand.cache'),
    this.i18n.t('auth.brand.provider'),
  ]);
}
