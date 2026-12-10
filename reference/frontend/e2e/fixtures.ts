import { randomBytes } from 'node:crypto';
import { test as base, expect, type APIRequestContext, type Page } from '@playwright/test';

/** Credentials of a throwaway Better Auth account; the password is random and never printed. */
export interface Credentials {
  readonly email: string;
  readonly password: string;
  /** The app user's first name: the adapter signs up with the email's local part as `name`. */
  readonly firstName: string;
}

/**
 * Failures the test expects. Any other API response with status ≥ 400, or any other browser error
 * (uncaught exception or console error), fails the test.
 */
export interface ExpectedFailures {
  api(status: number, path: RegExp): void;
  browser(message: RegExp): void;
}

interface Fixtures {
  credentials: Credentials;
  /** `page` signed in with a new account, on /products. */
  signedIn: Credentials;
  failures: ExpectedFailures;
}

export const test = base.extend<Fixtures>({
  failures: [
    async ({ context }, use) => {
      const allowed: { status: number; path: RegExp }[] = [];
      const allowedErrors: RegExp[] = [];
      const failures: string[] = [];
      const errors: string[] = [];
      const watch = (page: Page) => {
        page.on('pageerror', (error) => errors.push(error.message));
        page.on('console', (message) => {
          // Failed responses are checked below by status, not by the browser's log line.
          if (message.type() === 'error' && !message.text().startsWith('Failed to load resource'))
            errors.push(message.text());
        });
        page.on('response', (response) => {
          const path = new URL(response.url()).pathname;
          if (path.startsWith('/api/') && response.status() >= 400)
            failures.push(`${response.status()} ${response.request().method()} ${path}`);
        });
      };
      context.pages().forEach(watch);
      context.on('page', watch);
      await use({
        api: (status, path) => allowed.push({ status, path }),
        browser: (message) => allowedErrors.push(message),
      });
      const unexpected = failures.filter((failure) => {
        const [status, , path] = failure.split(' ');
        return !allowed.some(
          (rule) => String(rule.status) === status && rule.path.test(path ?? ''),
        );
      });
      expect(unexpected, 'unexpected API responses ≥ 400').toEqual([]);
      expect(
        errors.filter((error) => !allowedErrors.some((message) => message.test(error))),
        'browser errors',
      ).toEqual([]);
    },
    { auto: true },
  ],

  credentials: async ({ page }, use) => {
    const local = `e2e-${Date.now().toString(36)}-${randomBytes(3).toString('hex')}`;
    await use({
      email: `${local}@example.test`,
      password: randomBytes(18).toString('base64url'),
      firstName: local,
    });
    // Leaves no app user behind if the test did not delete the account itself.
    await deleteAppUser(page.request);
  },

  signedIn: async ({ page, credentials }, use) => {
    await page.goto('/login');
    await signUp(page, credentials);
    await expect(page).toHaveURL(/\/products(\?|$)/);
    await use(credentials);
  },
});

export { expect };

/** Signs up on the sign-in screen; Better Auth signs in right away. */
export async function signUp(page: Page, credentials: Credentials): Promise<void> {
  await page.getByRole('button', { name: 'Create one' }).click();
  await page.getByLabel('Email').fill(credentials.email);
  await page.locator('wx-sign-in input[type=password]').fill(credentials.password);
  await page.getByRole('button', { name: 'Create account' }).click();
}

/** A token for direct API calls, from the browser's session cookie. */
export async function accessToken(request: APIRequestContext): Promise<string | null> {
  const response = await request.get('/auth/token');
  if (!response.ok()) return null;
  const body: unknown = await response.json();
  return typeof body === 'object' &&
    body !== null &&
    'token' in body &&
    typeof body.token === 'string'
    ? body.token
    : null;
}

async function deleteAppUser(request: APIRequestContext): Promise<void> {
  const token = await accessToken(request);
  if (!token) return;
  const response = await request.delete('/api/me', {
    headers: { Authorization: `Bearer ${token}` },
  });
  // 404: the test already deleted it.
  expect([204, 404]).toContain(response.status());
}
