import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { Component, computed, inject, signal } from '@angular/core';
import { FormField, form, submit } from '@angular/forms/signals';
import { apiErrorKey, bodyRules, changedValues, serverErrors } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WX_DRAWER,
  WxButton,
  WxField,
  WxInput,
  WxNotification,
} from '@wernyx/ui';
import { injectCreateVariant, injectUpdateVariant } from '../../api/endpoints/products/products';
import { variantCreateRequestRules, variantUpdateRequestRules } from '../../api/body-rules';
import type { Variant } from '../../api/model';
import { injectFieldError } from '../field-error';
import { injectFormatPrice } from './variant-cache';

/** What the drawer is opened with: the product of a new variant, or the variant to edit. */
export type VariantDrawerData = { readonly productId: string } | { readonly variant: Variant };

/** What the drawer returns when closed: the saved variant, or undefined if cancelled. */
export type VariantDrawerResult = Variant;

/**
 * Create or edit a variant of a product. The price is typed in cents, as the contract stores it, and the
 * hint shows it as a price. Like the product drawer: `bodyRules` in the browser, `changedValues` for the
 * PATCH and the API's 422 errors on each field.
 */
@Component({
  selector: 'app-variant-drawer',
  imports: [FormField, TranslatePipe, WX_DRAWER, WxButton, WxField, WxInput, WxNotification],
  template: `
    <wx-drawer [heading]="(variant ? 'variants.editTitle' : 'variants.createTitle') | t">
      <form id="variant-form" class="grid gap-4" novalidate (submit)="save($event)">
        <wx-field [label]="'variants.name' | t" [error]="error(variantForm.name)">
          <input wxInput [formField]="variantForm.name" autocomplete="off" />
        </wx-field>
        <wx-field
          [label]="'variants.priceCents' | t"
          [hint]="priceHint()"
          [error]="error(variantForm.price_cents)"
        >
          <input
            wxInput
            type="number"
            inputmode="numeric"
            step="1"
            [formField]="variantForm.price_cents"
          />
        </wx-field>
        @if (formError(); as message) {
          <wx-notification tone="danger">{{ message }}</wx-notification>
        }
      </form>
      <div wxDrawerActions>
        <button wxButton appearance="secondary" type="button" (click)="ref.close()">
          {{ 'variants.cancel' | t }}
        </button>
        <button wxButton type="submit" form="variant-form" [loading]="variantForm().submitting()">
          {{ 'variants.save' | t }}
        </button>
      </div>
    </wx-drawer>
  `,
})
export class VariantDrawer {
  protected readonly ref = inject<DialogRef<VariantDrawerResult, VariantDrawer>>(DialogRef);
  private readonly data = inject<VariantDrawerData>(DIALOG_DATA);
  protected readonly variant = 'variant' in this.data ? this.data.variant : null;
  private readonly productId =
    'variant' in this.data ? this.data.variant.product_id : this.data.productId;
  private readonly i18n = inject(I18n);
  private readonly formatPrice = injectFormatPrice();
  private readonly create = injectCreateVariant();
  private readonly update = injectUpdateVariant();

  private readonly model = signal({
    name: this.variant?.name ?? '',
    price_cents: this.variant?.price_cents ?? 0,
  });
  protected readonly variantForm = form(this.model, (path) =>
    bodyRules(path, this.variant ? variantUpdateRequestRules : variantCreateRequestRules),
  );
  protected readonly error = injectFieldError();
  /** Errors that do not belong to a field (not found, offline…). */
  protected readonly formError = computed(() => this.variantForm().errors()[0]?.message);
  protected readonly priceHint = computed(() => {
    const cents = this.model().price_cents;
    return Number.isInteger(cents) && cents >= 0
      ? this.i18n.t('variants.priceHint', { price: this.formatPrice(cents) })
      : undefined;
  });

  protected async save(event: Event): Promise<void> {
    event.preventDefault();
    await submit(this.variantForm, async () => {
      try {
        if (!this.variant) {
          this.ref.close(
            await this.create.mutateAsync({ productId: this.productId, data: this.model() }),
          );
          return undefined;
        }
        // PATCH: only what changed; a field left out keeps its value.
        const data = changedValues(this.variantForm);
        this.ref.close(
          Object.keys(data).length
            ? await this.update.mutateAsync({ id: this.variant.id, data })
            : undefined,
        );
        return undefined;
      } catch (error) {
        return serverErrors(this.variantForm, error, {
          errorMessage: (failure) => this.i18n.t(apiErrorKey(failure)),
        });
      }
    });
  }
}
