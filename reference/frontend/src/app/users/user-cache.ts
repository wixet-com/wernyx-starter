import { inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { getAccountSummaryQueryKey } from '../../api/endpoints/account/account';
import {
  getGetUserQueryKey,
  getListUsersQueryKey,
  getMeQueryKey,
} from '../../api/endpoints/users/users';
import { ApiErrorResponseUserInUseCode } from '../../api/model';

/**
 * What to refresh after creating or deleting a user: the directory and, for a deleted one, its page.
 * The signed-in user is also a user, so their profile (`/me`) and summary are refreshed too.
 */
export function injectUsersChanged(): (deletedId?: string) => Promise<void> {
  const cache = inject(QueryClient);
  return async (deletedId) => {
    if (deletedId) cache.removeQueries({ queryKey: getGetUserQueryKey(deletedId) });
    await Promise.all([
      cache.invalidateQueries({ queryKey: getListUsersQueryKey() }),
      cache.invalidateQueries({ queryKey: getMeQueryKey() }),
      cache.invalidateQueries({ queryKey: getAccountSummaryQueryKey() }),
    ]);
  };
}

/**
 * App-specific error codes of `DELETE /users/{id}` (`api.errors.user_in_use`), taken from the contract:
 * if the API adds or renames one, the generated enum changes and the texts in `messages.ts` must follow.
 */
export const DELETE_USER_ERRORS = Object.values(ApiErrorResponseUserInUseCode);
