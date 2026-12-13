import { HttpClient } from '@angular/common/http';
import { inject } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { apiErrorKey, isApiError } from '@wernyx/api';
import { I18n, WxDialogs, WxToaster } from '@wernyx/ui';
import {
  deleteProduct,
  deleteVariant,
  getGetProductQueryKey,
  getListVariantsQueryKey,
  injectDeleteProduct,
  listVariants,
} from '../../api/endpoints/products/products';
import { ApiErrorResponseInUseCode, type Product } from '../../api/model';
import { injectProductsChanged } from './product-cache';

/** The largest page `GET /products/{id}/variants` allows (`listVariantsQuery.limit.max`). */
const PAGE = 100;

/**
 * Deletes a product after confirming it. `DELETE /products/{id}` answers `409 in_use` while the product
 * has variants: the dialog then offers to delete them first, and the product after them. Resolves to
 * true when the product was deleted (the caches are already refreshed and the toast shown).
 *
 *   private readonly removeProduct = injectRemoveProduct();
 *   if (await this.removeProduct(product)) await this.router.navigateByUrl('/products');
 */
export function injectRemoveProduct(): (product: Product) => Promise<boolean> {
  const i18n = inject(I18n);
  const http = inject(HttpClient);
  const cache = inject(QueryClient);
  const dialogs = inject(WxDialogs);
  const toaster = inject(WxToaster);
  const removeOne = injectDeleteProduct();
  const productsChanged = injectProductsChanged();
  const errorMessage = (error: unknown) => i18n.t(apiErrorKey(error));

  /** Deletes every variant, a page at a time from the start (cursors would skip deleted rows), then the product. */
  async function removeWithVariants(id: string): Promise<void> {
    for (;;) {
      const page = await listVariants(http, id, { limit: PAGE });
      if (!page.items.length) break;
      await Promise.all(page.items.map((variant) => deleteVariant(http, variant.id)));
    }
    await deleteProduct(http, id);
  }

  return async (product) => {
    let inUse = false;
    const confirmed = await dialogs.confirmDelete({
      name: product.name,
      message: i18n.t('products.deleteConfirm'),
      action: async () => {
        try {
          await removeOne.mutateAsync({ id: product.id });
        } catch (error) {
          // Not a failure: the API asks for the variants to go first, which the next dialog offers.
          if (isApiError(error) && error.code === ApiErrorResponseInUseCode.in_use) inUse = true;
          else throw error;
        }
      },
      errorMessage,
    });
    if (!confirmed) return false;
    if (inUse) {
      const removed = await dialogs.confirm({
        heading: i18n.t('products.inUseHeading', { name: product.name }),
        message: i18n.t('products.inUseMessage'),
        confirmLabel: i18n.t('products.deleteWithVariants'),
        tone: 'danger',
        action: () => removeWithVariants(product.id),
        errorMessage,
      });
      if (!removed) {
        // Some variants may be gone even if it failed halfway: the product's listing is refreshed.
        await cache.invalidateQueries({ queryKey: getListVariantsQueryKey(product.id) });
        return false;
      }
    }
    cache.removeQueries({ queryKey: getGetProductQueryKey(product.id) });
    cache.removeQueries({ queryKey: getListVariantsQueryKey(product.id) });
    toaster.success(i18n.t('products.deleted'));
    await productsChanged();
    return true;
  };
}
