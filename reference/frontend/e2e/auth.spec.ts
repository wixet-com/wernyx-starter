import { expect, signUp, test } from './fixtures';

test('a signed-out visit goes to sign-in and comes back after signing up', async ({
  page,
  credentials,
}) => {
  await page.goto('/products');
  await expect(page).toHaveURL(/\/login\?returnUrl=/);

  await signUp(page, credentials);
  await expect(page).toHaveURL(/\/products(\?|$)/);
  // GET /me creates the app user from the token's claims.
  await expect(page.locator('app-shell header')).toContainText(credentials.firstName);
  await expect(page.locator('wx-data-table')).toBeVisible();
});

test('signing out in one tab signs out the other ones without reloading', async ({
  context,
  page,
  signedIn,
}) => {
  const other = await context.newPage();
  await other.goto('/products');
  await expect(other.locator('app-shell header')).toContainText(signedIn.firstName);

  await page.getByRole('button', { name: 'Sign out' }).click();
  await expect(page).toHaveURL(/\/login/);
  await expect(other).toHaveURL(/\/login/);

  expect((await page.request.get('/auth/token')).status()).toBe(401);
  // The API token lives only in memory: nothing that looks like a JWT in browser storage.
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage, ...sessionStorage }));
  expect(stored).not.toMatch(/eyJ[\w-]+\.[\w-]+\./);
});

test('deleting the account signs out', async ({ page, signedIn }) => {
  await page.getByRole('link', { name: 'Account' }).click();
  await expect(page.locator('app-account-page dl', { hasText: signedIn.email })).toBeVisible();

  await page.getByRole('button', { name: 'Delete account' }).click();
  const dialog = page.locator('wx-confirm-dialog');
  await dialog.getByRole('textbox').fill(signedIn.email);
  await dialog.getByRole('button', { name: 'Delete' }).click();
  await expect(page).toHaveURL(/\/login/);
});
