import '@angular/compiler';
import { DIALOG_DATA, DialogRef } from '@angular/cdk/dialog';
import { provideZonelessChangeDetection } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { provideWixetApi } from '@wernyx/api';
import { provideI18n } from '@wernyx/ui';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Product } from '../../api/model';
import { APP_EN, APP_ES } from '../messages';
import { ProductDrawer } from './product-drawer';

const PRODUCT: Product = {
  id: '0190a6f0-0000-7000-8000-000000000001',
  user_id: '0190a6f0-0000-7000-8000-000000000002',
  name: 'Lamp',
  description: 'Desk lamp',
};

async function render(data: Product | null, locale: 'en' | 'es' = 'en') {
  const close = vi.fn();
  TestBed.configureTestingModule({
    providers: [
      provideZonelessChangeDetection(),
      provideWixetApi(),
      provideHttpClientTesting(),
      provideI18n({ en: APP_EN, es: APP_ES }),
      { provide: DialogRef, useValue: { close } },
      { provide: DIALOG_DATA, useValue: data },
    ],
  });
  localStorage.setItem('wx-locale', locale);
  const fixture = TestBed.createComponent(ProductDrawer);
  await fixture.whenStable();
  const element: HTMLElement = fixture.nativeElement;
  const http = TestBed.inject(HttpTestingController);
  const type = async (selector: string, value: string) => {
    const field = element.querySelector<HTMLInputElement | HTMLTextAreaElement>(selector);
    if (!field) throw new Error(`Missing ${selector}`);
    field.value = value;
    field.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  };
  const save = async () => {
    element.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
    await fixture.whenStable();
  };
  const text = () => element.textContent ?? '';
  return { close, http, type, save, text, fixture };
}

describe('product drawer', () => {
  afterEach(() => {
    TestBed.inject(HttpTestingController).verify();
    TestBed.resetTestingModule();
    localStorage.clear();
  });

  it("checks the contract's basic rules in the browser: an empty form is not sent", async () => {
    const { save, http, text, close } = await render(null);
    await save();
    http.expectNone('/api/products');
    expect(text().match(/Required\./g)).toHaveLength(2);
    expect(close).not.toHaveBeenCalled();
  });

  it('says the limit of a value that is too long, and a blank value is required', async () => {
    const { type, save, http, text } = await render(null);
    await type('input', 'x'.repeat(101));
    await type('textarea', '   ');
    await save();
    http.expectNone('/api/products');
    expect(text()).toContain('At most 100 characters.');
    expect(text()).toContain('Required.');
  });

  it('creates and returns the saved product', async () => {
    const { type, save, http, close } = await render(null);
    await type('input', 'Lamp');
    await type('textarea', 'Desk lamp');
    await save();
    const request = http.expectOne('/api/products');
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual({ name: 'Lamp', description: 'Desk lamp' });
    request.flush(PRODUCT);
    await vi.waitFor(() => expect(close).toHaveBeenCalledWith(PRODUCT));
  });

  it('edits with a PATCH of the changed fields only, and sends nothing if nothing changed', async () => {
    const { type, save, http, close } = await render(PRODUCT);
    await save();
    http.expectNone(`/api/products/${PRODUCT.id}`);
    expect(close).toHaveBeenCalledWith(undefined);

    await type('textarea', 'New description');
    await save();
    const request = http.expectOne(`/api/products/${PRODUCT.id}`);
    expect(request.request.method).toBe('PATCH');
    expect(request.request.body).toEqual({ description: 'New description' });
    request.flush({ ...PRODUCT, description: 'New description' });
    await vi.waitFor(() =>
      expect(close).toHaveBeenLastCalledWith({ ...PRODUCT, description: 'New description' }),
    );
  });

  it('does not send a field cleared while editing', async () => {
    const { type, save, http, text, close } = await render(PRODUCT);
    await type('input', '');
    await save();
    http.expectNone(`/api/products/${PRODUCT.id}`);
    expect(text()).toContain('Required.');
    expect(close).not.toHaveBeenCalled();
  });

  it('shows what only the API can reject (422) on its field', async () => {
    const { type, save, http, text, fixture, close } = await render(PRODUCT);
    await type('input', 'Lamp 2');
    await save();
    const request = http.expectOne(`/api/products/${PRODUCT.id}`);
    expect(request.request.body).toEqual({ name: 'Lamp 2' });
    request.flush(
      {
        code: 'validation_error',
        message: 'Invalid input',
        errors: { name: [{ code: 'invalid_value', message: 'Invalid value' }] },
      },
      { status: 422, statusText: 'Unprocessable Entity' },
    );
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(text()).toContain('Invalid value.');
    });
    expect(close).not.toHaveBeenCalled();
  });

  it("translates the API's errors into the user's language, never showing its English message", async () => {
    const { type, save, http, text, fixture } = await render(PRODUCT, 'es');
    await type('input', 'Lamp 2');
    await type('textarea', 'New description');
    await save();
    http.expectOne(`/api/products/${PRODUCT.id}`).flush(
      {
        code: 'validation_error',
        message: 'Invalid input',
        errors: {
          // The server's limit (`params`) is said in the user's language.
          name: [{ code: 'length', message: 'Invalid length', params: { min: 1, max: 1000 } }],
          // A code the app does not know gets a generic text.
          description: [{ code: 'not_allowed', message: 'Not allowed here' }],
        },
      },
      { status: 422, statusText: 'Unprocessable Entity' },
    );
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(text()).toContain('Como máximo 1000 caracteres.');
      expect(text()).toContain('Valor no válido.');
    });
    expect(text()).not.toMatch(/Invalid length|Not allowed here/);
  });

  it('keeps a non-field error on the form, translated', async () => {
    const { type, save, http, text, fixture } = await render(PRODUCT);
    await type('input', 'Lamp 2');
    await save();
    http
      .expectOne(`/api/products/${PRODUCT.id}`)
      .flush({ code: 'not_found', message: 'Not found' }, { status: 404, statusText: 'Not Found' });
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(text()).toContain('It does not exist or you do not have access to it.');
    });
  });
});
