import { inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { getAccountSummaryQueryKey } from '../../api/endpoints/account/account';
import { getListProductsQueryKey } from '../../api/endpoints/products/products';

/** Keys of `GET /users/{id}/products` (the nested listing), whatever the user and parameters. */
const NESTED_PRODUCTS = /^\/api\/users\/[^/]+\/products$/;

/**
 * What to refresh after creating, editing, duplicating or deleting a product: both listings (all their pages and
 * filters) and the account summary, which counts them.
 *
 *   private readonly productsChanged = injectProductsChanged();
 *   await this.productsChanged();
 */
export function injectProductsChanged(): () => Promise<void> {
  const cache = inject(QueryClient);
  return async () => {
    await Promise.all([
      cache.invalidateQueries({ queryKey: getListProductsQueryKey() }),
      cache.invalidateQueries({
        predicate: (query) => NESTED_PRODUCTS.test(String(query.queryKey[0])),
      }),
      cache.invalidateQueries({ queryKey: getAccountSummaryQueryKey() }),
    ]);
  };
}
