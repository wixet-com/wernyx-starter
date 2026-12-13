import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { QueryClient, type CreateQueryResult } from '@tanstack/angular-query-experimental';
import { apiErrorKey, listContract, listParams } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxDialogs,
  WxDrawers,
  WxNotification,
  WxPageHeader,
  WxPageHeaderActions,
  WxToaster,
} from '@wernyx/ui';
import { WX_DATA_TABLE, injectDataTable, wxColumns } from '@wernyx/ui/data-table';
import {
  getGetUserQueryKey,
  injectDeleteUser,
  injectListUsers,
  type ListUsersQueryError,
  type ListUsersQueryResult,
} from '../../api/endpoints/users/users';
import type { UserRecord } from '../../api/model';
import { listUsersQuery } from '../../api/list-queries';
import { DELETE_USER_ERRORS, injectUsersChanged } from './user-cache';
import { UserDrawer } from './user-drawer';

/**
 * `GET /users`: substring search by first and last name (at least 3 characters each, read from the
 * schema), sorting by either, and a cursor. The table does not apply a shorter term.
 */
export const USERS = listContract(listUsersQuery, {
  filters: { first_name: 'contains', last_name: 'contains' },
});
const col = wxColumns<UserRecord>();

@Component({
  selector: 'app-users-page',
  host: { class: 'grid gap-6' },
  imports: [
    RouterLink,
    TranslatePipe,
    WX_DATA_TABLE,
    WxButton,
    WxNotification,
    WxPageHeader,
    WxPageHeaderActions,
  ],
  template: `
    <wx-page-header [heading]="'users.title' | t" [description]="'users.description' | t">
      <div wxPageHeaderActions>
        <button wxButton iconStart="plus" (click)="create()">{{ 'users.create' | t }}</button>
      </div>
    </wx-page-header>

    @if (users.isError()) {
      <wx-notification tone="danger" [heading]="'users.loadError' | t">
        {{ loadError() }}
        <button wxButton appearance="secondary" size="s" (click)="users.refetch()">
          {{ 'ui.table.retry' | t }}
        </button>
      </wx-notification>
    }

    <wx-data-table
      [table]="table"
      [label]="'users.list' | t"
      [loading]="users.isPending()"
      [error]="users.isError()"
      [emptyHeading]="'users.empty' | t"
      [emptyDescription]="'users.emptyDescription' | t"
    >
      <ng-template wxCell="first_name" let-user>
        <a
          class="break-words rounded-md font-semibold text-primary no-underline outline-none hover:underline focus-visible:ring-3 focus-visible:ring-focus/30"
          [routerLink]="user.id"
          >{{ user.first_name }}</a
        >
      </ng-template>
      <ng-template wxCell="id" let-user>
        <span class="font-mono text-xs text-fg-muted">{{ user.id }}</span>
      </ng-template>
      <ng-template wxCell="actions" let-user>
        <button wxButton appearance="danger" size="s" iconStart="trash-2" (click)="remove(user)">
          {{ 'users.delete' | t }}
        </button>
      </ng-template>
    </wx-data-table>
  `,
})
export class UsersPage {
  private readonly i18n = inject(I18n);
  private readonly dialogs = inject(WxDialogs);
  private readonly drawers = inject(WxDrawers);
  private readonly toaster = inject(WxToaster);
  private readonly deleteUser = injectDeleteUser();
  private readonly usersChanged = injectUsersChanged();
  private readonly cache = inject(QueryClient);

  private readonly columns = computed(() => [
    col.accessor('first_name', {
      header: this.i18n.t('users.firstName'),
      meta: { mobile: 'title', filter: { type: 'text' } },
    }),
    col.accessor('last_name', {
      header: this.i18n.t('users.lastName'),
      meta: { filter: { type: 'text' } },
    }),
    col.accessor('id', { header: this.i18n.t('users.id'), meta: { mobile: 'hidden' } }),
    col.display({ id: 'actions', header: this.i18n.t('users.actions') }),
  ]);

  private readonly page = signal<CreateQueryResult<
    ListUsersQueryResult,
    ListUsersQueryError
  > | null>(null);

  protected readonly table = injectDataTable<UserRecord>({
    columns: this.columns,
    getRowId: (user) => user.id,
    mode: 'server',
    listContract: USERS,
    data: () => this.page()?.data()?.items,
    nextCursor: () => this.page()?.data()?.next_cursor,
    url: true,
  });

  protected readonly users = injectListUsers(() => listParams(this.table.request(), USERS));
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.users.error())));

  constructor() {
    this.page.set(this.users);
  }

  protected async create(): Promise<void> {
    const created = await this.drawers.open<UserRecord>(UserDrawer, {
      ariaLabel: this.i18n.t('users.createTitle'),
    });
    if (!created) return;
    this.toaster.success(this.i18n.t('users.created'));
    // The API returns the created user: its page opens without another request.
    this.cache.setQueryData(getGetUserQueryKey(created.id), created);
    await this.usersChanged();
  }

  protected async remove(user: UserRecord): Promise<void> {
    const deleted = await this.dialogs.confirmDelete({
      name: `${user.first_name} ${user.last_name}`,
      message: this.i18n.t('users.deleteConfirm'),
      action: () => this.deleteUser.mutateAsync({ id: user.id }),
      errorMessage: (error) => this.i18n.t(apiErrorKey(error, DELETE_USER_ERRORS)),
    });
    if (!deleted) return;
    this.toaster.success(this.i18n.t('users.deleted'));
    await this.usersChanged(user.id);
  }
}
