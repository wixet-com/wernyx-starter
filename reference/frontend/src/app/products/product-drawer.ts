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
import { injectCreateProduct, injectUpdateProduct } from '../../api/endpoints/products/products';
import { productCreateRequestRules, productUpdateRequestRules } from '../../api/body-rules';
import type { Product } from '../../api/model';
import { injectFieldError } from '../field-error';

/** What the drawer returns when closed: the saved product, or undefined if cancelled. */
export type ProductDrawerResult = Product;

/**
 * Create or edit a product. Editing sends only the changed fields (`changedValues`). The browser checks
 * the contract's basic rules (`bodyRules`, generated from the OpenAPI document) before sending; the API
 * remains the authority and its 422 errors are shown on each field with `serverErrors`.
 */
@Component({
  selector: 'app-product-drawer',
  imports: [FormField, TranslatePipe, WX_DRAWER, WxButton, WxField, WxInput, WxNotification],
  template: `
    <wx-drawer [heading]="(product ? 'products.editTitle' : 'products.createTitle') | t">
      <form id="product-form" class="grid gap-4" novalidate (submit)="save($event)">
        <wx-field [label]="'products.name' | t" [error]="error(productForm.name)">
          <input wxInput [formField]="productForm.name" autocomplete="off" />
        </wx-field>
        <wx-field
          [label]="'products.descriptionField' | t"
          [error]="error(productForm.description)"
        >
          <textarea wxInput rows="5" [formField]="productForm.description"></textarea>
        </wx-field>
        @if (formError(); as message) {
          <wx-notification tone="danger">{{ message }}</wx-notification>
        }
      </form>
      <div wxDrawerActions>
        <button wxButton appearance="secondary" type="button" (click)="ref.close()">
          {{ 'products.cancel' | t }}
        </button>
        <button wxButton type="submit" form="product-form" [loading]="productForm().submitting()">
          {{ 'products.save' | t }}
        </button>
      </div>
    </wx-drawer>
  `,
})
export class ProductDrawer {
  protected readonly ref = inject<DialogRef<ProductDrawerResult, ProductDrawer>>(DialogRef);
  protected readonly product = inject<Product | null>(DIALOG_DATA);
  private readonly i18n = inject(I18n);
  private readonly create = injectCreateProduct();
  private readonly update = injectUpdateProduct();

  private readonly model = signal({
    name: this.product?.name ?? '',
    description: this.product?.description ?? '',
  });
  protected readonly productForm = form(this.model, (path) =>
    bodyRules(path, this.product ? productUpdateRequestRules : productCreateRequestRules),
  );
  protected readonly error = injectFieldError();
  /** Errors that do not belong to a field (not found, conflict, offline…). */
  protected readonly formError = computed(() => this.productForm().errors()[0]?.message);

  protected async save(event: Event): Promise<void> {
    event.preventDefault();
    await submit(this.productForm, async () => {
      try {
        if (!this.product) {
          this.ref.close(await this.create.mutateAsync({ data: this.model() }));
          return undefined;
        }
        // PATCH: only what changed; a field left out keeps its value.
        const data = changedValues(this.productForm);
        this.ref.close(
          Object.keys(data).length
            ? await this.update.mutateAsync({ id: this.product.id, data })
            : undefined,
        );
        return undefined;
      } catch (error) {
        return serverErrors(this.productForm, error, {
          errorMessage: (failure) => this.i18n.t(apiErrorKey(failure)),
        });
      }
    });
  }
}
