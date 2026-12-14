import '@angular/compiler';
import { provideZonelessChangeDetection } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { provideRouter } from '@angular/router';
import { provideWxApi } from '@wernyx/api';
import { WxAuthSession } from '@wernyx/auth';
import { WxDialogs, provideI18n } from '@wernyx/ui';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { AccountSummary, Profile } from '../../api/model';
import { APP_EN, APP_ES } from '../messages';
import { AccountPage } from './account-page';

const SUMMARY: AccountSummary = {
  user: {
    id: '0190a6f0-0000-7000-8000-00000000000a',
    email: 'ana@example.com',
    first_name: 'Ana',
    last_name: 'García',
  },
  product_count: 1,
};

const PROFILE: Profile = { bio: 'Woodworker', language: 'es' };

/** The profile is requested once the summary arrives, like the latest products. */
async function answerProfile(
  http: HttpTestingController,
  answer: Profile | 'missing',
): Promise<void> {
  const request = await vi.waitFor(() => http.expectOne('/api/me/profile'));
  if (answer === 'missing') {
    request.flush(
      { code: 'not_found', message: 'Profile not found' },
      { status: 404, statusText: 'Not Found' },
    );
  } else {
    request.flush(answer);
  }
}

async function render() {
  const signOut = vi.fn(async () => ({ ok: true as const, step: { kind: 'done' as const } }));
  // The dialog is the library's; here it confirms straight away and runs the action.
  const confirmDelete = vi.fn(async (options: { action?: () => Promise<unknown> }) => {
    await options.action?.();
    return true;
  });
  TestBed.configureTestingModule({
    providers: [
      provideZonelessChangeDetection(),
      provideRouter([]),
      provideWxApi(),
      provideHttpClientTesting(),
      provideI18n({ en: APP_EN, es: APP_ES }),
      { provide: WxAuthSession, useValue: { signOut } },
      { provide: WxDialogs, useValue: { confirmDelete } },
    ],
  });
  localStorage.setItem('wx-locale', 'en');
  const fixture = TestBed.createComponent(AccountPage);
  await fixture.whenStable();
  const http = TestBed.inject(HttpTestingController);
  const element: HTMLElement = fixture.nativeElement;
  return { fixture, http, element, signOut, confirmDelete };
}

describe('account page', () => {
  afterEach(() => {
    TestBed.inject(HttpTestingController).verify();
    TestBed.resetTestingModule();
    localStorage.clear();
  });

  it('lists the latest products through the nested route, with the local user id', async () => {
    const { fixture, http, element } = await render();
    // Nothing nested is requested before the summary gives the app's id.
    http.expectOne('/api/me/summary').flush(SUMMARY);
    const latest = await vi.waitFor(() =>
      http.expectOne((request) => request.url === `/api/users/${SUMMARY.user.id}/products`),
    );
    expect(latest.request.params.get('limit')).toBe('5');
    latest.flush({
      items: [{ id: 'p1', user_id: SUMMARY.user.id, name: 'Lamp', description: 'Desk lamp' }],
      has_more: false,
      next_cursor: null,
    });
    await answerProfile(http, PROFILE);
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(element.textContent).toContain('Lamp');
    });
  });

  it('shows the profile, each language named in itself', async () => {
    const { fixture, http, element } = await render();
    http.expectOne('/api/me/summary').flush(SUMMARY);
    await vi.waitFor(() =>
      http
        .expectOne((request) => request.url.endsWith('/products'))
        .flush({ items: [], has_more: false }),
    );
    await answerProfile(http, PROFILE);
    await vi.waitFor(async () => {
      await fixture.whenStable();
      const profile = element.querySelector('section[aria-labelledby="account-profile"]');
      expect(profile?.textContent).toContain('Woodworker');
      expect(profile?.querySelector('[lang="es"]')?.textContent).toBe('Español');
      expect(profile?.textContent).toContain('Edit profile');
    });
  });

  it('a user without a profile is told so, without an error or an edit button', async () => {
    const { fixture, http, element } = await render();
    http.expectOne('/api/me/summary').flush(SUMMARY);
    await vi.waitFor(() =>
      http
        .expectOne((request) => request.url.endsWith('/products'))
        .flush({ items: [], has_more: false }),
    );
    await answerProfile(http, 'missing');
    await vi.waitFor(async () => {
      await fixture.whenStable();
      const profile = element.querySelector('section[aria-labelledby="account-profile"]');
      expect(profile?.textContent).toContain('You have no profile yet.');
      expect(profile?.textContent).not.toContain('Could not load your profile.');
      expect(profile?.textContent).not.toContain('Edit profile');
    });
  });

  it('deletes the account and then signs out', async () => {
    const { fixture, http, element, signOut, confirmDelete } = await render();
    http.expectOne('/api/me/summary').flush(SUMMARY);
    await vi.waitFor(() =>
      http
        .expectOne((request) => request.url.endsWith('/products'))
        .flush({ items: [], has_more: false }),
    );
    await answerProfile(http, PROFILE);
    await fixture.whenStable();

    const button = [...element.querySelectorAll('button')].find(
      (candidate) => candidate.textContent?.trim() === 'Delete account',
    );
    button?.click();
    expect(confirmDelete).toHaveBeenCalledWith(
      expect.objectContaining({ name: SUMMARY.user.email, requireTyping: true }),
    );
    const request = await vi.waitFor(() => http.expectOne('/api/me'));
    expect(request.request.method).toBe('DELETE');
    request.flush(null, { status: 204, statusText: 'No Content' });
    await vi.waitFor(() => expect(signOut).toHaveBeenCalled());
  });
});
