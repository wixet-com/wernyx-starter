import { Component, computed, inject, input } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { apiErrorKey } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WxButton,
  WxCard,
  WxDescriptionList,
  WxDialogs,
  WxDrawers,
  WxNotification,
  WxPageHeader,
  WxPageHeaderActions,
  WxToaster,
  type WxBreadcrumb,
} from '@wernyx/ui';
import {
  injectDeleteVariant,
  injectGetProduct,
  injectGetVariant,
} from '../../api/endpoints/products/products';
import type { Variant } from '../../api/model';
import { injectFormatPrice, injectVariantsChanged } from './variant-cache';
import { VariantDrawer, type VariantDrawerData, type VariantDrawerResult } from './variant-drawer';

/**
 * One variant (`GET /variants/{id}`). Like products, another user's variant answers `not_found`. The
 * breadcrumbs name its product, loaded once the variant says which one it is.
 */
@Component({
  selector: 'app-variant-page',
  host: { class: 'grid gap-6' },
  imports: [
    RouterLink,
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
      [heading]="variant.data()?.name ?? ('variants.detail' | t)"
      [loading]="variant.isPending()"
      [breadcrumbs]="breadcrumbs()"
    >
      @if (variant.data(); as current) {
        <div wxPageHeaderActions class="flex flex-wrap gap-2">
          <button wxButton appearance="secondary" iconStart="pencil" (click)="edit(current)">
            {{ 'variants.edit' | t }}
          </button>
          <button wxButton appearance="danger" iconStart="trash-2" (click)="remove(current)">
            {{ 'variants.delete' | t }}
          </button>
        </div>
      }
    </wx-page-header>

    @if (variant.isError()) {
      <wx-notification tone="danger" [heading]="'variants.detailLoadError' | t">{{
        loadError()
      }}</wx-notification>
    } @else if (variant.data(); as current) {
      <wx-card class="block p-6">
        <dl wxDescriptionList>
          <div>
            <dt>{{ 'variants.price' | t }}</dt>
            <dd class="tabular-nums">{{ formatPrice(current.price_cents) }}</dd>
          </div>
          <div>
            <dt>{{ 'variants.product' | t }}</dt>
            <dd>
              <a
                class="rounded-md text-primary outline-none hover:underline focus-visible:ring-3 focus-visible:ring-focus/30"
                [routerLink]="['/products', current.product_id]"
                >{{ product.data()?.name ?? current.product_id }}</a
              >
            </dd>
          </div>
          <div>
            <dt>{{ 'variants.id' | t }}</dt>
            <dd class="wx-mono">{{ current.id }}</dd>
          </div>
        </dl>
      </wx-card>
    }
  `,
})
export class VariantPage {
  /** Route parameter (`withComponentInputBinding`). */
  readonly id = input.required<string>();

  private readonly i18n = inject(I18n);
  private readonly router = inject(Router);
  private readonly dialogs = inject(WxDialogs);
  private readonly drawers = inject(WxDrawers);
  private readonly toaster = inject(WxToaster);
  private readonly deleteVariant = injectDeleteVariant();
  private readonly variantsChanged = injectVariantsChanged();
  protected readonly formatPrice = injectFormatPrice();

  protected readonly variant = injectGetVariant(() => this.id());
  private readonly productId = computed(() => this.variant.data()?.product_id ?? '');
  protected readonly product = injectGetProduct(
    () => this.productId(),
    () => ({ query: { enabled: this.productId() !== '' } }),
  );
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.variant.error())));
  protected readonly breadcrumbs = computed<readonly WxBreadcrumb[]>(() => {
    const productId = this.productId();
    return [
      { label: this.i18n.t('products.title'), link: '/products' },
      {
        label: this.product.data()?.name ?? '',
        link: productId ? `/products/${productId}` : undefined,
        loading: !this.product.data(),
      },
      { label: this.variant.data()?.name ?? '', loading: this.variant.isPending() },
    ];
  });

  protected async edit(variant: Variant): Promise<void> {
    const saved = await this.drawers.open<VariantDrawerResult, VariantDrawerData>(VariantDrawer, {
      ariaLabel: this.i18n.t('variants.editTitle'),
      data: { variant },
    });
    if (!saved) return;
    this.toaster.success(this.i18n.t('variants.updated'));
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
    await this.router.navigate(['/products', variant.product_id]);
  }
}
