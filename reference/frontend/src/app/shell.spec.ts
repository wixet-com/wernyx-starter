import '@angular/compiler';
import { provideZonelessChangeDetection, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { provideRouter } from '@angular/router';
import { provideWxApi } from '@wernyx/api';
import { WxAuthSession } from '@wernyx/auth';
import { provideI18n } from '@wernyx/ui';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { APP_EN, APP_ES } from './messages';
import { Shell } from './shell';

async function render() {
  TestBed.configureTestingModule({
    providers: [
      provideZonelessChangeDetection(),
      provideRouter([]),
      provideWxApi(),
      provideHttpClientTesting(),
      provideI18n({ en: APP_EN, es: APP_ES }),
      {
        provide: WxAuthSession,
        useValue: {
          user: signal({ email: 'ana@example.com' }),
          pending: signal(false),
          signOut: vi.fn(),
        },
      },
    ],
  });
  localStorage.setItem('wx-locale', 'en');
  const fixture = TestBed.createComponent(Shell);
  await fixture.whenStable();
  const element: HTMLElement = fixture.nativeElement;
  return {
    fixture,
    http: TestBed.inject(HttpTestingController),
    text: () => element.textContent ?? '',
  };
}

describe('shell', () => {
  afterEach(() => {
    TestBed.inject(HttpTestingController).verify();
    TestBed.resetTestingModule();
    localStorage.clear();
  });

  it('shows the name of the local user', async () => {
    const { fixture, http, text } = await render();
    http
      .expectOne('/api/me')
      .flush({ id: 'u1', email: 'ana@example.com', first_name: 'Ana', last_name: 'García' });
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(text()).toContain('Ana García');
    });
    expect(text()).not.toContain(APP_EN.app.notLinked);
  });

  it('says once that the identity has no account in the app (403 account_not_linked)', async () => {
    const { fixture, http, text } = await render();
    http
      .expectOne('/api/me')
      .flush(
        { code: 'account_not_linked', message: 'Not linked' },
        { status: 403, statusText: 'Forbidden' },
      );
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(text()).toContain(APP_EN.api.errors.account_not_linked);
    });
    // The provider's email stays as the name.
    expect(text()).toContain('ana@example.com');
  });
});
