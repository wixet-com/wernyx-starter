import { inject } from '@angular/core';
import type { FieldTree } from '@angular/forms/signals';
import { fieldIssueText } from '@wernyx/api';
import { I18n } from '@wernyx/ui';

/**
 * Translated text of a field's first error, once it has been touched (or submitted).
 * Works the same for what the API returns (422) and for the browser's checks (`bodyRules` or any Angular
 * validator the form adds); a length or range checked in the browser also says the limit. A code with no
 * text shows a generic one in the user's language, never the server's English `message`. If the API
 * gains its own issue codes, list them here (`fieldIssueText(error, { issueCodes: ['dates'] })`) with their texts in
 * `api.issues`.
 *
 *   protected readonly error = injectFieldError();
 *   <wx-field [error]="error(form.name)">
 */
export function injectFieldError(): <T>(field: FieldTree<T>) => string | undefined {
  const i18n = inject(I18n);
  return (field) => {
    const state = field();
    if (!state.touched()) return undefined;
    const [error] = state.errors();
    if (!error) return undefined;
    const text = fieldIssueText(error);
    return i18n.t(text?.key ?? 'api.issues.invalid_value', text?.params);
  };
}
