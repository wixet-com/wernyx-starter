import { Component, computed, inject, input } from '@angular/core';
import { Router } from '@angular/router';
import { QueryClient } from '@tanstack/angular-query-experimental';
import { apiErrorKey } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxCard,
  WxDescriptionList,
  WxDrawers,
  WxNotification,
  WxPageHeader,
  WxPageHeaderActions,
  WxToaster,
  type WxBreadcrumb,
} from '@wernyx/ui';
import {
  getGetProductQueryKey,
  injectDuplicateProduct,
  injectGetProduct,
} from '../../api/endpoints/products/products';
import type { Product } from '../../api/model';
import { injectProductsChanged } from './product-cache';
import { ProductDrawer, type ProductDrawerResult } from './product-drawer';
import { injectRemoveProduct } from './product-removal';
import { ProductVariants } from './product-variants';

/**
 * One product (`GET /products/{id}`). Another user's product answers `not_found`, like a missing one:
 * the page cannot tell them apart, and it should not.
 */
@Component({
  selector: 'app-product-page',
  host: { class: 'grid gap-6' },
  imports: [
    ProductVariants,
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
      [heading]="product.data()?.name ?? ('products.detail' | t)"
      [loading]="product.isPending()"
      [breadcrumbs]="breadcrumbs()"
    >
      @if (product.data(); as current) {
        <div wxPageHeaderActions class="flex flex-wrap gap-2">
          <button wxButton appearance="secondary" iconStart="pencil" (click)="edit(current)">
            {{ 'products.edit' | t }}
          </button>
          <button
            wxButton
            appearance="secondary"
            iconStart="copy"
            [loading]="duplicateProduct.isPending()"
            (click)="duplicate(current)"
          >
            {{ 'products.duplicate' | t }}
          </button>
          <button wxButton appearance="danger" iconStart="trash-2" (click)="remove(current)">
            {{ 'products.delete' | t }}
          </button>
        </div>
      }
    </wx-page-header>

    @if (product.isError()) {
      <wx-notification tone="danger" [heading]="'products.detailLoadError' | t">{{
        loadError()
      }}</wx-notification>
    } @else if (product.data(); as current) {
      <wx-card class="block p-6">
        <dl wxDescriptionList>
          <div>
            <dt>{{ 'products.descriptionField' | t }}</dt>
            <dd class="whitespace-pre-line break-words">{{ current.description || '—' }}</dd>
          </div>
          <div>
            <dt>{{ 'products.id' | t }}</dt>
            <dd class="wx-mono">{{ current.id }}</dd>
          </div>
          <div>
            <dt>{{ 'products.owner' | t }}</dt>
            <dd class="wx-mono">{{ current.user_id }}</dd>
          </div>
        </dl>
      </wx-card>

      <app-product-variants [productId]="current.id" />
    }
  `,
})
export class ProductPage {
  /** Route parameter (`withComponentInputBinding`). */
  readonly id = input.required<string>();

  private readonly i18n = inject(I18n);
  private readonly router = inject(Router);
  private readonly drawers = inject(WxDrawers);
  private readonly toaster = inject(WxToaster);
  private readonly cache = inject(QueryClient);
  private readonly removeProduct = injectRemoveProduct();
  protected readonly duplicateProduct = injectDuplicateProduct();
  private readonly productsChanged = injectProductsChanged();

  protected readonly product = injectGetProduct(() => this.id());
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.product.error())));
  protected readonly breadcrumbs = computed<readonly WxBreadcrumb[]>(() => [
    { label: this.i18n.t('products.title'), link: '/products' },
    { label: this.product.data()?.name ?? '', loading: this.product.isPending() },
  ]);

  protected async edit(product: Product): Promise<void> {
    const saved = await this.drawers.open<ProductDrawerResult, Product>(ProductDrawer, {
      ariaLabel: this.i18n.t('products.editTitle'),
      data: product,
    });
    if (!saved) return;
    // PATCH returns the product after the change: show it now, then refresh the lists that include it.
    this.cache.setQueryData(getGetProductQueryKey(product.id), saved);
    this.toaster.success(this.i18n.t('products.updated'));
    await this.productsChanged();
  }

  /** `POST /products/{id}/duplicate`: the copy has a new id and the same fields; the page moves to it. */
  protected async duplicate(product: Product): Promise<void> {
    let copy: Product;
    try {
      copy = await this.duplicateProduct.mutateAsync({ id: product.id });
    } catch (error) {
      this.toaster.error(this.i18n.t(apiErrorKey(error)));
      return;
    }
    this.cache.setQueryData(getGetProductQueryKey(copy.id), copy);
    this.toaster.success(this.i18n.t('products.duplicated'));
    await this.productsChanged();
    await this.router.navigate(['/products', copy.id]);
  }

  /** Asks first; a product with variants offers to delete them too (`injectRemoveProduct`). */
  protected async remove(product: Product): Promise<void> {
    if (await this.removeProduct(product)) await this.router.navigateByUrl('/products');
  }
}
