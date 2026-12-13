import { inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { I18n } from '@wernyx/ui';
import {
  getGetVariantQueryKey,
  getListVariantsQueryKey,
} from '../../api/endpoints/products/products';
import type { Variant } from '../../api/model';

/**
 * What to refresh after creating, editing or deleting a variant: the product's listing (all its pages)
 * and the variant's page, which gets the saved variant or is dropped for a deleted one.
 *
 *   private readonly variantsChanged = injectVariantsChanged();
 *   await this.variantsChanged(saved);
 *   await this.variantsChanged(variant, { deleted: true });
 */
export function injectVariantsChanged(): (
  variant: Variant,
  options?: { deleted?: boolean },
) => Promise<void> {
  const cache = inject(QueryClient);
  return async (variant, options) => {
    if (options?.deleted) cache.removeQueries({ queryKey: getGetVariantQueryKey(variant.id) });
    else cache.setQueryData(getGetVariantQueryKey(variant.id), variant);
    await cache.invalidateQueries({ queryKey: getListVariantsQueryKey(variant.product_id) });
  };
}

/**
 * A price in cents as a number with two decimals, in the user's language ("12.50", "12,50"). The API
 * stores no currency, so none is shown.
 */
export function injectFormatPrice(): (cents: number) => string {
  const i18n = inject(I18n);
  return (cents) =>
    i18n.formatNumber(cents / 100, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
}
