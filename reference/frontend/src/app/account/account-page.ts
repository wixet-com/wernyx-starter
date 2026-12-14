import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { apiErrorKey, isApiError } from '@wernyx/api';
import { WxAuthSession } from '@wernyx/auth';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxCard,
  WxDescriptionList,
  WxDialogs,
  WxDrawers,
  WxKpi,
  WxNotification,
  WxPageHeader,
  WxResourceActions,
  WxResourceHeader,
  WxToaster,
  LOCALE_NAMES,
} from '@wernyx/ui';
import { injectAccountSummary, injectDeleteMe } from '../../api/endpoints/account/account';
import { injectListUserProducts } from '../../api/endpoints/products/products';
import { getGetProfileQueryKey, injectGetProfile } from '../../api/endpoints/users/users';
import { ApiErrorResponseNotFoundCode, type Language, type Profile } from '../../api/model';
import { ProfileDrawer, type ProfileDrawerResult } from './profile-drawer';

/** How many recent products the account shows; the full list is on the products page. */
const LATEST = 5;

/**
 * The app's user (not Better Auth's): wernyx creates it on first access with the token.
 *
 * - Summary: `GET /me/summary`.
 * - Profile: `GET /me/profile` (bio and language), edited with `PATCH /me/profile`. It is created with
 *   the account; a `404` means this user has none.
 * - Latest products: the nested listing `GET /users/{id}/products`, which only answers for the
 *   signed-in user's own id.
 * - Delete account: `DELETE /me`, then sign out. Deleting the profile does not close the provider's
 *   session; signing in again would create an empty profile.
 */
@Component({
  selector: 'app-account-page',
  host: { class: 'grid gap-6' },
  imports: [
    RouterLink,
    TranslatePipe,
    WxButton,
    WxCard,
    WxDescriptionList,
    WxKpi,
    WxNotification,
    WxPageHeader,
    WxResourceActions,
    WxResourceHeader,
  ],
  template: `
    <wx-page-header [heading]="'account.title' | t" [description]="'account.description' | t" />

    @if (summary.isError()) {
      <wx-notification tone="danger" [heading]="'account.loadError' | t">
        {{ loadError() }}
        <button wxButton appearance="secondary" size="s" (click)="summary.refetch()">
          {{ 'ui.table.retry' | t }}
        </button>
      </wx-notification>
    } @else {
      <div class="grid gap-6 md:grid-cols-[16rem_minmax(0,1fr)] md:items-start">
        <wx-kpi
          [label]="'account.products' | t"
          [value]="summary.data()?.product_count ?? null"
          [loading]="summary.isPending()"
        />
        @if (user(); as user) {
          <wx-card class="block p-6">
            <dl wxDescriptionList>
              <div>
                <dt>{{ 'account.email' | t }}</dt>
                <dd>{{ user.email }}</dd>
              </div>
              <div>
                <dt>{{ 'account.firstName' | t }}</dt>
                <dd>{{ user.first_name }}</dd>
              </div>
              <div>
                <dt>{{ 'account.lastName' | t }}</dt>
                <dd>{{ user.last_name || '—' }}</dd>
              </div>
              <div>
                <dt>{{ 'account.id' | t }}</dt>
                <dd class="wx-mono">{{ user.id }}</dd>
              </div>
            </dl>
          </wx-card>
        }
      </div>

      @if (user()) {
        <section class="grid gap-4" aria-labelledby="account-profile">
          <wx-resource-header
            headingId="account-profile"
            [heading]="'profile.title' | t"
            [description]="'profile.description' | t"
          >
            @if (profile.data(); as current) {
              <button
                wxResourceActions
                wxButton
                appearance="secondary"
                size="s"
                iconStart="pencil"
                (click)="editProfile(current)"
              >
                {{ 'profile.edit' | t }}
              </button>
            }
          </wx-resource-header>
          <wx-card class="block p-6">
            @if (profileMissing()) {
              <p class="m-0 text-sm text-fg-muted">{{ 'profile.missing' | t }}</p>
            } @else if (profile.isError()) {
              <p class="m-0 text-sm text-danger">{{ 'profile.loadError' | t }}</p>
            } @else if (profile.isPending()) {
              <p class="m-0 text-sm text-fg-muted">{{ 'ui.table.loading' | t }}</p>
            } @else if (profile.data(); as current) {
              <dl wxDescriptionList>
                <div>
                  <dt>{{ 'profile.bio' | t }}</dt>
                  <dd class="whitespace-pre-line break-words">{{ current.bio || '—' }}</dd>
                </div>
                <div>
                  <dt>{{ 'profile.language' | t }}</dt>
                  <dd [attr.lang]="current.language">{{ languageName(current.language) }}</dd>
                </div>
              </dl>
            }
          </wx-card>
        </section>
      }

      @if (user(); as user) {
        <section class="grid gap-4" aria-labelledby="account-latest">
          <wx-resource-header
            headingId="account-latest"
            [heading]="'account.latest' | t"
            [description]="'account.latestDescription' | t"
          >
            <a wxResourceActions wxButton appearance="secondary" size="s" routerLink="/products">{{
              'account.seeAll' | t
            }}</a>
          </wx-resource-header>
          <wx-card class="block">
            @if (latest.isError()) {
              <p class="m-0 text-sm text-danger">{{ 'account.latestError' | t }}</p>
            } @else if (latest.isPending()) {
              <p class="m-0 text-sm text-fg-muted">{{ 'ui.table.loading' | t }}</p>
            } @else if (latest.data()?.items?.length) {
              <ul class="m-0 list-none divide-y divide-border p-0">
                @for (product of latest.data()?.items; track product.id) {
                  <li class="grid gap-0.5 py-3 first:pt-0 last:pb-0">
                    <a
                      class="justify-self-start rounded-md font-semibold text-primary no-underline outline-none hover:underline focus-visible:ring-3 focus-visible:ring-focus/30"
                      [routerLink]="['/products', product.id]"
                      >{{ product.name }}</a
                    >
                    @if (product.description) {
                      <span class="truncate text-sm text-fg-muted">{{ product.description }}</span>
                    }
                  </li>
                }
              </ul>
            } @else {
              <p class="m-0 text-sm text-fg-muted">{{ 'account.latestEmpty' | t }}</p>
            }
          </wx-card>
        </section>

        <section class="grid gap-4" aria-labelledby="account-delete">
          <wx-resource-header
            headingId="account-delete"
            [heading]="'account.deleteHeading' | t"
            [description]="'account.deleteDescription' | t"
          >
            <button
              wxResourceActions
              wxButton
              appearance="danger"
              iconStart="trash-2"
              (click)="deleteAccount(user.email)"
            >
              {{ 'account.deleteAction' | t }}
            </button>
          </wx-resource-header>
        </section>
      }
    }
  `,
})
export class AccountPage {
  private readonly i18n = inject(I18n);
  private readonly auth = inject(WxAuthSession);
  private readonly dialogs = inject(WxDialogs);
  private readonly drawers = inject(WxDrawers);
  private readonly toaster = inject(WxToaster);
  private readonly cache = inject(QueryClient);
  private readonly deleteMe = injectDeleteMe();

  protected readonly summary = injectAccountSummary();
  protected readonly user = computed(() => this.summary.data()?.user);
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.summary.error())));

  /** Waits for the account, like the latest products: the profile is created with it. */
  protected readonly profile = injectGetProfile(() => ({
    query: { enabled: this.user() !== undefined },
  }));
  /** `404`: this user has no profile, which is not a failure to load. */
  protected readonly profileMissing = computed(() => {
    const error = this.profile.error();
    return isApiError(error) && error.code === ApiErrorResponseNotFoundCode.not_found;
  });

  /** Waits for the local id: the nested route takes the app's UUID, not the provider's `sub`. */
  protected readonly latest = injectListUserProducts(
    () => this.user()?.id ?? '',
    { limit: LATEST, sort: 'id', direction: 'desc' },
    () => ({ query: { enabled: this.user() !== undefined } }),
  );

  /** Each language in itself, as the edit form lists them. */
  protected languageName(language: Language): string {
    return LOCALE_NAMES[language];
  }

  protected async editProfile(profile: Profile): Promise<void> {
    const saved = await this.drawers.open<ProfileDrawerResult, Profile>(ProfileDrawer, {
      ariaLabel: this.i18n.t('profile.editTitle'),
      data: profile,
    });
    if (!saved) return;
    // PATCH returns the profile after the change.
    this.cache.setQueryData(getGetProfileQueryKey(), saved);
    this.toaster.success(this.i18n.t('profile.updated'));
  }

  protected async deleteAccount(email: string): Promise<void> {
    const deleted = await this.dialogs.confirmDelete({
      name: email,
      requireTyping: true,
      message: this.i18n.t('account.deleteConfirm'),
      action: () => this.deleteMe.mutateAsync(),
      errorMessage: (error) => this.i18n.t(apiErrorKey(error)),
    });
    if (!deleted) return;
    this.toaster.success(this.i18n.t('account.deleted'));
    // Signing out clears the cache and goes to the sign-in screen (provideAuthNavigation).
    const result = await this.auth.signOut();
    if (!result.ok) this.toaster.error(this.i18n.t('app.signOutFailed'));
  }
}
