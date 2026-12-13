import { DialogRef } from '@angular/cdk/dialog';
import { Component, computed, inject, signal } from '@angular/core';
import { FormField, form, submit } from '@angular/forms/signals';
import { apiErrorKey, bodyRules, serverErrors } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WX_DRAWER,
  WxButton,
  WxField,
  WxInput,
  WxNotification,
} from '@wernyx/ui';
import { injectCreateUser } from '../../api/endpoints/users/users';
import { userCreateRequestRules } from '../../api/body-rules';
import type { UserRecord } from '../../api/model';
import { injectFieldError } from '../field-error';

/**
 * Creates a user in the public directory. The drawer closes with the created user (`201` returns it),
 * or undefined if cancelled. The browser checks the contract's basic rules (`bodyRules`); the API
 * remains the authority and its 422 errors go to each field with `serverErrors`.
 */
@Component({
  selector: 'app-user-drawer',
  imports: [FormField, TranslatePipe, WX_DRAWER, WxButton, WxField, WxInput, WxNotification],
  template: `
    <wx-drawer [heading]="'users.createTitle' | t">
      <form id="user-form" class="grid gap-4" novalidate (submit)="save($event)">
        <wx-field [label]="'users.firstName' | t" [error]="error(userForm.first_name)">
          <input wxInput [formField]="userForm.first_name" autocomplete="off" />
        </wx-field>
        <wx-field [label]="'users.lastName' | t" [error]="error(userForm.last_name)">
          <input wxInput [formField]="userForm.last_name" autocomplete="off" />
        </wx-field>
        @if (formError(); as message) {
          <wx-notification tone="danger">{{ message }}</wx-notification>
        }
      </form>
      <div wxDrawerActions>
        <button wxButton appearance="secondary" type="button" (click)="ref.close()">
          {{ 'users.cancel' | t }}
        </button>
        <button wxButton type="submit" form="user-form" [loading]="userForm().submitting()">
          {{ 'users.save' | t }}
        </button>
      </div>
    </wx-drawer>
  `,
})
export class UserDrawer {
  protected readonly ref = inject<DialogRef<UserRecord, UserDrawer>>(DialogRef);
  private readonly i18n = inject(I18n);
  private readonly create = injectCreateUser();

  private readonly model = signal({ first_name: '', last_name: '' });
  protected readonly userForm = form(this.model, (path) => bodyRules(path, userCreateRequestRules));
  protected readonly error = injectFieldError();
  protected readonly formError = computed(() => this.userForm().errors()[0]?.message);

  protected async save(event: Event): Promise<void> {
    event.preventDefault();
    await submit(this.userForm, async () => {
      try {
        this.ref.close(await this.create.mutateAsync({ data: this.model() }));
        return undefined;
      } catch (error) {
        return serverErrors(this.userForm, error, {
          errorMessage: (failure) => this.i18n.t(apiErrorKey(failure)),
        });
      }
    });
  }
}
