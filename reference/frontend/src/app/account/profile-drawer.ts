import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { Component, computed, inject, signal } from '@angular/core';
import { FormField, form, submit } from '@angular/forms/signals';
import { apiErrorKey, bodyRules, changedValues, serverErrors } from '@wernyx/api';
import {
  I18n,
  LOCALE_NAMES,
  TranslatePipe,
  WX_DRAWER,
  WxButton,
  WxField,
  WxInput,
  WxNativeSelect,
  WxNotification,
} from '@wernyx/ui';
import { injectUpdateProfile } from '../../api/endpoints/users/users';
import { profileUpdateRequestRules } from '../../api/body-rules';
import { Language, type Profile } from '../../api/model';
import { injectFieldError } from '../field-error';

/** What the drawer returns when closed: the saved profile, or undefined if cancelled or unchanged. */
export type ProfileDrawerResult = Profile;

/**
 * Edit the profile (`PATCH /me/profile`): only the changed fields are sent. The bio's length is checked
 * in the browser with the contract's rule (at most 500 characters). Each language is named in itself,
 * like the language switch.
 */
@Component({
  selector: 'app-profile-drawer',
  imports: [
    FormField,
    TranslatePipe,
    WX_DRAWER,
    WxButton,
    WxField,
    WxInput,
    WxNativeSelect,
    WxNotification,
  ],
  template: `
    <wx-drawer [heading]="'profile.editTitle' | t">
      <form id="profile-form" class="grid gap-4" novalidate (submit)="save($event)">
        <wx-field
          [label]="'profile.bio' | t"
          [hint]="'profile.bioHint' | t"
          [error]="error(profileForm.bio)"
        >
          <textarea wxInput rows="6" [formField]="profileForm.bio"></textarea>
        </wx-field>
        <wx-field [label]="'profile.language' | t" [error]="error(profileForm.language)">
          <select wxNativeSelect [formField]="profileForm.language">
            @for (language of languages; track language) {
              <option [value]="language" [attr.lang]="language">{{ names[language] }}</option>
            }
          </select>
        </wx-field>
        @if (formError(); as message) {
          <wx-notification tone="danger">{{ message }}</wx-notification>
        }
      </form>
      <div wxDrawerActions>
        <button wxButton appearance="secondary" type="button" (click)="ref.close()">
          {{ 'profile.cancel' | t }}
        </button>
        <button wxButton type="submit" form="profile-form" [loading]="profileForm().submitting()">
          {{ 'profile.save' | t }}
        </button>
      </div>
    </wx-drawer>
  `,
})
export class ProfileDrawer {
  protected readonly ref = inject<DialogRef<ProfileDrawerResult, ProfileDrawer>>(DialogRef);
  private readonly profile = inject<Profile>(DIALOG_DATA);
  private readonly i18n = inject(I18n);
  private readonly update = injectUpdateProfile();

  /** The contract's languages; if it adds one, `LOCALE_NAMES` must name it or this fails to compile. */
  protected readonly languages = Object.values(Language);
  protected readonly names: Readonly<Record<Language, string>> = LOCALE_NAMES;

  private readonly model = signal({ bio: this.profile.bio, language: this.profile.language });
  protected readonly profileForm = form(this.model, (path) =>
    bodyRules(path, profileUpdateRequestRules),
  );
  protected readonly error = injectFieldError();
  /** Errors that do not belong to a field (no profile, offline…). */
  protected readonly formError = computed(() => this.profileForm().errors()[0]?.message);

  protected async save(event: Event): Promise<void> {
    event.preventDefault();
    await submit(this.profileForm, async () => {
      try {
        // PATCH: only what changed; a field left out keeps its value.
        const data = changedValues(this.profileForm);
        this.ref.close(
          Object.keys(data).length ? await this.update.mutateAsync({ data }) : undefined,
        );
        return undefined;
      } catch (error) {
        return serverErrors(this.profileForm, error, {
          errorMessage: (failure) => this.i18n.t(apiErrorKey(failure)),
        });
      }
    });
  }
}
