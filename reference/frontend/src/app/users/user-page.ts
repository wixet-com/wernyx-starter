import { Component, computed, inject, input } from '@angular/core';
import { Router } from '@angular/router';
import { apiErrorKey } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxCard,
  WxDescriptionList,
  WxDialogs,
  WxNotification,
  WxPageHeader,
  WxPageHeaderActions,
  WxToaster,
  type WxBreadcrumb,
} from '@wernyx/ui';
import { injectDeleteUser, injectGetUser } from '../../api/endpoints/users/users';
import type { UserRecord } from '../../api/model';
import { DELETE_USER_ERRORS, injectUsersChanged } from './user-cache';

/** One user of the public directory (`GET /users/{id}`). */
@Component({
  selector: 'app-user-page',
  host: { class: 'grid gap-6' },
  imports: [
    TranslatePipe,
    WxButton,
    WxCard,
    WxDescriptionList,
    WxNotification,
    WxPageHeader,
    WxPageHeaderActions,
  ],
  template: `
    <wx-page-header
      [heading]="fullName() || ('users.detail' | t)"
      [loading]="user.isPending()"
      [breadcrumbs]="breadcrumbs()"
    >
      @if (user.data(); as current) {
        <div wxPageHeaderActions>
          <button wxButton appearance="danger" iconStart="trash-2" (click)="remove(current)">
            {{ 'users.delete' | t }}
          </button>
        </div>
      }
    </wx-page-header>

    @if (user.isError()) {
      <wx-notification tone="danger" [heading]="'users.detailLoadError' | t">{{
        loadError()
      }}</wx-notification>
    } @else if (user.data(); as current) {
      <wx-card class="block p-6">
        <dl wxDescriptionList>
          <div>
            <dt>{{ 'users.firstName' | t }}</dt>
            <dd>{{ current.first_name }}</dd>
          </div>
          <div>
            <dt>{{ 'users.lastName' | t }}</dt>
            <dd>{{ current.last_name }}</dd>
          </div>
          <div>
            <dt>{{ 'users.id' | t }}</dt>
            <dd class="wx-mono">{{ current.id }}</dd>
          </div>
        </dl>
      </wx-card>
    }
  `,
})
export class UserPage {
  /** Route parameter (`withComponentInputBinding`). */
  readonly id = input.required<string>();

  private readonly i18n = inject(I18n);
  private readonly router = inject(Router);
  private readonly dialogs = inject(WxDialogs);
  private readonly toaster = inject(WxToaster);
  private readonly deleteUser = injectDeleteUser();
  private readonly usersChanged = injectUsersChanged();

  protected readonly user = injectGetUser(() => this.id());
  protected readonly fullName = computed(() => {
    const user = this.user.data();
    return user ? `${user.first_name} ${user.last_name}`.trim() : '';
  });
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.user.error())));
  protected readonly breadcrumbs = computed<readonly WxBreadcrumb[]>(() => [
    { label: this.i18n.t('users.title'), link: '/users' },
    { label: this.fullName(), loading: this.user.isPending() },
  ]);

  protected async remove(user: UserRecord): Promise<void> {
    const deleted = await this.dialogs.confirmDelete({
      name: `${user.first_name} ${user.last_name}`.trim(),
      message: this.i18n.t('users.deleteConfirm'),
      action: () => this.deleteUser.mutateAsync({ id: user.id }),
      errorMessage: (error) => this.i18n.t(apiErrorKey(error, DELETE_USER_ERRORS)),
    });
    if (!deleted) return;
    this.toaster.success(this.i18n.t('users.deleted'));
    await this.usersChanged(user.id);
    await this.router.navigateByUrl('/users');
  }
}
