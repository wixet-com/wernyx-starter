import '@angular/compiler';
import { DialogRef } from '@angular/cdk/dialog';
import { provideZonelessChangeDetection } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { listParams, provideWixetApi } from '@wernyx/api';
import { provideI18n } from '@wernyx/ui';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { APP_EN, APP_ES } from '../messages';
import { UserDrawer } from './user-drawer';
import { USERS } from './users-page';

describe('users listing contract', () => {
  it('reads from the contract that searches need at least 3 characters, and does not send shorter ones', () => {
    expect(USERS).toMatchObject({
      sortKeys: ['id', 'first_name', 'last_name'],
      filters: { first_name: 'contains', last_name: 'contains' },
      filterLengths: { first_name: { min: 3, max: 100 }, last_name: { min: 3, max: 100 } },
    });
    const params = listParams(
      {
        sorting: [],
        filters: { first_name: 'an', last_name: ' Gar ' },
        pageSize: 20,
        cursor: null,
      },
      USERS,
    );
    expect(params).toEqual({ limit: 20, sort: 'id', direction: 'desc', last_name: 'Gar' });
  });
});

async function renderDrawer() {
  const close = vi.fn();
  TestBed.configureTestingModule({
    providers: [
      provideZonelessChangeDetection(),
      provideWixetApi(),
      provideHttpClientTesting(),
      provideI18n({ en: APP_EN, es: APP_ES }),
      { provide: DialogRef, useValue: { close } },
    ],
  });
  localStorage.setItem('wx-locale', 'en');
  const fixture = TestBed.createComponent(UserDrawer);
  await fixture.whenStable();
  const element: HTMLElement = fixture.nativeElement;
  const [firstName, lastName] = [...element.querySelectorAll<HTMLInputElement>('input')];
  const type = async (input: HTMLInputElement | undefined, value: string) => {
    if (!input) throw new Error('Missing input');
    input.value = value;
    input.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  };
  const save = async () => {
    element.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
    await fixture.whenStable();
  };
  return {
    close,
    http: TestBed.inject(HttpTestingController),
    fixture,
    firstName,
    lastName,
    type,
    save,
    text: () => element.textContent ?? '',
  };
}

describe('user drawer', () => {
  afterEach(() => {
    TestBed.inject(HttpTestingController).verify();
    TestBed.resetTestingModule();
    localStorage.clear();
  });

  it('creates the user and closes with the one the API returns (201)', async () => {
    const { firstName, lastName, type, save, http, close } = await renderDrawer();
    await type(firstName, 'Ana');
    await type(lastName, 'García');
    await save();
    const request = http.expectOne('/api/users');
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual({ first_name: 'Ana', last_name: 'García' });
    const created = {
      id: '0190a6f0-0000-7000-8000-000000000002',
      first_name: 'Ana',
      last_name: 'García',
    };
    request.flush(created, { status: 201, statusText: 'Created' });
    await vi.waitFor(() => expect(close).toHaveBeenCalledWith(created));
  });

  it('does not send blank names: the browser checks the contract first', async () => {
    const { firstName, type, save, http, text, close } = await renderDrawer();
    await type(firstName, '  ');
    await save();
    http.expectNone('/api/users');
    expect(text().match(/Required\./g)).toHaveLength(2);
    expect(close).not.toHaveBeenCalled();
  });

  it('shows on its field what the API rejects', async () => {
    const { firstName, lastName, type, save, http, fixture, text, close } = await renderDrawer();
    await type(firstName, 'Ana');
    await type(lastName, 'García');
    await save();
    http.expectOne('/api/users').flush(
      {
        code: 'validation_error',
        message: 'Invalid input',
        errors: { last_name: [{ code: 'required', message: 'Required' }] },
      },
      { status: 422, statusText: 'Unprocessable Entity' },
    );
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(text()).toContain('Required.');
    });
    expect(close).not.toHaveBeenCalled();
  });
});
