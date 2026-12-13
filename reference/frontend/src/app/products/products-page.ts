import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import type { CreateQueryResult } from '@tanstack/angular-query-experimental';
import { apiErrorKey, listContract, listParams } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxDrawers,
  WxNotification,
  WxPageHeader,
  WxPageHeaderActions,
  WxToaster,
} from '@wernyx/ui';
import { WX_DATA_TABLE, injectDataTable, wxColumns } from '@wernyx/ui/data-table';
import {
  injectListProducts,
  type ListProductsQueryError,
  type ListProductsQueryResult,
} from '../../api/endpoints/products/products';
import type { Product } from '../../api/model';
import { listProductsQuery } from '../../api/list-queries';
import { injectProductsChanged } from './product-cache';
import { ProductDrawer, type ProductDrawerResult } from './product-drawer';
import { injectRemoveProduct } from './product-removal';

/** Sort, limits and filters of the listing, read from the orval-generated schema. If the API changes, this fails. */
const PRODUCTS = listContract(listProductsQuery, { filters: { name: 'contains' } });
const col = wxColumns<Product>();

@Component({
  selector: 'app-products-page',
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
    <wx-page-header [heading]="'products.title' | t" [description]="'products.description' | t">
      <div wxPageHeaderActions>
        <button wxButton iconStart="plus" (click)="open(null)">{{ 'products.create' | t }}</button>
      </div>
    </wx-page-header>

    @if (products.isError()) {
      <wx-notification tone="danger" [heading]="'products.loadError' | t">
        {{ loadError() }}
        <button wxButton appearance="secondary" size="s" (click)="products.refetch()">
          {{ 'ui.table.retry' | t }}
        </button>
      </wx-notification>
    }

    <wx-data-table
      [table]="table"
      [label]="'products.list' | t"
      [loading]="products.isPending()"
      [error]="products.isError()"
      [emptyHeading]="'products.empty' | t"
      [emptyDescription]="'products.emptyDescription' | t"
    >
      <ng-template wxCell="name" let-product>
        <a
          class="break-words rounded-md font-semibold text-primary no-underline outline-none hover:underline focus-visible:ring-3 focus-visible:ring-focus/30"
          [routerLink]="product.id"
          >{{ product.name }}</a
        >
      </ng-template>
      <ng-template wxCell="id" let-product>
        <span class="font-mono text-xs text-fg-muted">{{ product.id }}</span>
      </ng-template>
      <ng-template wxCell="actions" let-product>
        <div class="flex flex-wrap gap-1">
          <button
            wxButton
            appearance="secondary"
            size="s"
            iconStart="pencil"
            (click)="open(product)"
          >
            {{ 'products.edit' | t }}
          </button>
          <button
            wxButton
            appearance="danger"
            size="s"
            iconStart="trash-2"
            (click)="remove(product)"
          >
            {{ 'products.delete' | t }}
          </button>
        </div>
      </ng-template>
    </wx-data-table>
  `,
})
export class ProductsPage {
  private readonly i18n = inject(I18n);
  private readonly drawers = inject(WxDrawers);
  private readonly toaster = inject(WxToaster);
  private readonly removeProduct = injectRemoveProduct();
  private readonly productsChanged = injectProductsChanged();

  private readonly columns = computed(() => [
    col.accessor('name', {
      header: this.i18n.t('products.name'),
      meta: { mobile: 'title', filter: { type: 'text' } },
    }),
    col.accessor('description', { header: this.i18n.t('products.descriptionField') }),
    col.accessor('id', { header: this.i18n.t('products.id'), meta: { mobile: 'hidden' } }),
    col.display({ id: 'actions', header: this.i18n.t('products.actions') }),
  ]);

  // The table reads its data when constructed, before the query exists: this signal links them.
  private readonly page = signal<CreateQueryResult<
    ListProductsQueryResult,
    ListProductsQueryError
  > | null>(null);

  protected readonly table = injectDataTable<Product>({
    columns: this.columns,
    getRowId: (product) => product.id,
    mode: 'server',
    listContract: PRODUCTS,
    data: () => this.page()?.data()?.items,
    nextCursor: () => this.page()?.data()?.next_cursor,
    url: true,
  });

  /** Table sort, filter and page → listing parameters. Changing any of them fetches again. */
  protected readonly products = injectListProducts(() =>
    listParams(this.table.request(), PRODUCTS),
  );

  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.products.error())));

  constructor() {
    this.page.set(this.products);
  }

  protected async open(product: Product | null): Promise<void> {
    const saved = await this.drawers.open<ProductDrawerResult, Product | null>(ProductDrawer, {
      ariaLabel: this.i18n.t(product ? 'products.editTitle' : 'products.createTitle'),
      data: product,
    });
    if (!saved) return;
    this.toaster.success(this.i18n.t(product ? 'products.updated' : 'products.created'));
    await this.productsChanged();
  }

  /** Asks first; a product with variants offers to delete them too (`injectRemoveProduct`). */
  protected async remove(product: Product): Promise<void> {
    await this.removeProduct(product);
  }
}
