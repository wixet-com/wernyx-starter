import { Component, computed, inject, input, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import type { CreateQueryResult } from '@tanstack/angular-query-experimental';
import { apiErrorKey, listContract, listParams } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxDialogs,
  WxDrawers,
  WxNotification,
  WxResourceActions,
  WxResourceHeader,
  WxToaster,
} from '@wernyx/ui';
import { WX_DATA_TABLE, injectDataTable, wxColumns } from '@wernyx/ui/data-table';
import {
  injectDeleteVariant,
  injectListVariants,
  type ListVariantsQueryError,
  type ListVariantsQueryResult,
} from '../../api/endpoints/products/products';
import { listVariantsQuery } from '../../api/list-queries';
import type { Variant } from '../../api/model';
import { injectFormatPrice, injectVariantsChanged } from './variant-cache';
import { VariantDrawer, type VariantDrawerData, type VariantDrawerResult } from './variant-drawer';

/** Sort and limits of the listing, from the contract: only by id, newest first. */
const VARIANTS = listContract(listVariantsQuery);
const col = wxColumns<Variant>();

/**
 * The variants of one product (`GET /products/{product_id}/variants`, a cursor page), with create, edit
 * and delete. Another user's product answers `not_found`, so this section only appears on a product the
 * page could load.
 */
@Component({
  selector: 'app-product-variants',
  host: { class: 'grid gap-4' },
  imports: [
    RouterLink,
    TranslatePipe,
    WX_DATA_TABLE,
    WxButton,
    WxNotification,
    WxResourceActions,
    WxResourceHeader,
  ],
  template: `
    <wx-resource-header
      headingId="product-variants"
      [heading]="'variants.title' | t"
      [description]="'variants.description' | t"
    >
      <button wxResourceActions wxButton size="s" iconStart="plus" (click)="open(null)">
        {{ 'variants.create' | t }}
      </button>
    </wx-resource-header>

    @if (variants.isError()) {
      <wx-notification tone="danger" [heading]="'variants.loadError' | t">
        {{ loadError() }}
        <button wxButton appearance="secondary" size="s" (click)="variants.refetch()">
          {{ 'ui.table.retry' | t }}
        </button>
      </wx-notification>
    }

    <wx-data-table
      [table]="table"
      [label]="'variants.list' | t"
      [loading]="variants.isPending()"
      [error]="variants.isError()"
      [emptyHeading]="'variants.empty' | t"
      [emptyDescription]="'variants.emptyDescription' | t"
    >
      <ng-template wxCell="name" let-variant>
        <a
          class="break-words rounded-md font-semibold text-primary no-underline outline-none hover:underline focus-visible:ring-3 focus-visible:ring-focus/30"
          [routerLink]="['/variants', variant.id]"
          >{{ variant.name }}</a
        >
      </ng-template>
      <ng-template wxCell="price_cents" let-variant>
        <span class="tabular-nums">{{ formatPrice(variant.price_cents) }}</span>
      </ng-template>
      <ng-template wxCell="actions" let-variant>
        <div class="flex flex-wrap gap-1">
          <button
            wxButton
            appearance="secondary"
            size="s"
            iconStart="pencil"
            (click)="open(variant)"
          >
            {{ 'variants.edit' | t }}
          </button>
          <button
            wxButton
            appearance="danger"
            size="s"
            iconStart="trash-2"
            (click)="remove(variant)"
          >
            {{ 'variants.delete' | t }}
          </button>
        </div>
      </ng-template>
    </wx-data-table>
  `,
})
export class ProductVariants {
  readonly productId = input.required<string>();

  private readonly i18n = inject(I18n);
  private readonly dialogs = inject(WxDialogs);
  private readonly drawers = inject(WxDrawers);
  private readonly toaster = inject(WxToaster);
  private readonly deleteVariant = injectDeleteVariant();
  private readonly variantsChanged = injectVariantsChanged();
  protected readonly formatPrice = injectFormatPrice();

  private readonly columns = computed(() => [
    col.accessor('name', { header: this.i18n.t('variants.name'), meta: { mobile: 'title' } }),
    col.accessor('price_cents', { header: this.i18n.t('variants.price') }),
    col.display({ id: 'actions', header: this.i18n.t('variants.actions') }),
  ]);

  // The table reads its data when constructed, before the query exists: this signal links them.
  private readonly page = signal<CreateQueryResult<
    ListVariantsQueryResult,
    ListVariantsQueryError
  > | null>(null);

  protected readonly table = injectDataTable<Variant>({
    columns: this.columns,
    getRowId: (variant) => variant.id,
    mode: 'server',
    listContract: VARIANTS,
    data: () => this.page()?.data()?.items,
    nextCursor: () => this.page()?.data()?.next_cursor,
  });

  /** Sort and page → listing parameters. A cursor belongs to one product: the API rejects it under another. */
  protected readonly variants = injectListVariants(
    () => this.productId(),
    () => listParams(this.table.request(), VARIANTS),
  );
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.variants.error())));

  constructor() {
    this.page.set(this.variants);
  }

  protected async open(variant: Variant | null): Promise<void> {
    const saved = await this.drawers.open<VariantDrawerResult, VariantDrawerData>(VariantDrawer, {
      ariaLabel: this.i18n.t(variant ? 'variants.editTitle' : 'variants.createTitle'),
      data: variant ? { variant } : { productId: this.productId() },
    });
    if (!saved) return;
    this.toaster.success(this.i18n.t(variant ? 'variants.updated' : 'variants.created'));
    await this.variantsChanged(saved);
  }

  protected async remove(variant: Variant): Promise<void> {
    const deleted = await this.dialogs.confirmDelete({
      name: variant.name,
      message: this.i18n.t('variants.deleteConfirm'),
      action: () => this.deleteVariant.mutateAsync({ id: variant.id }),
      errorMessage: (error) => this.i18n.t(apiErrorKey(error)),
    });
    if (!deleted) return;
    this.toaster.success(this.i18n.t('variants.deleted'));
    await this.variantsChanged(variant, { deleted: true });
  }
}
