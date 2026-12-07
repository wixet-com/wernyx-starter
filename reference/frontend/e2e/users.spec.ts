import { accessToken, expect, test } from './fixtures';

test('create, filter, open and delete a user', async ({ page, signedIn: _ }) => {
  const lastName = `Testington${Date.now().toString(36)}`;
  await page.getByRole('link', { name: 'Users' }).click();
  await page.getByRole('button', { name: 'New user' }).click();
  const drawer = page.locator('app-user-drawer');
  await drawer.getByLabel('First name').fill('Zoe');
  await drawer.getByLabel('Last name').fill(lastName);
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer).toBeHidden();

  await page.getByRole('button', { name: 'Filter by Last name' }).click();
  const popover = page.locator('.cdk-overlay-container');
  const search = popover.getByRole('searchbox');
  // The API needs at least 3 characters: the browser does not send a shorter term.
  await search.fill('Te');
  await expect(popover).toContainText('At least 3 characters');
  await expect(popover.getByRole('button', { name: 'Apply' })).toBeDisabled();
  await search.fill(lastName);
  await popover.getByRole('button', { name: 'Apply' }).click();
  await expect(page).toHaveURL(/f\.last_name=/);
  const rows = page.locator('wx-data-table tbody tr');
  await expect(rows).toHaveCount(1);

  await rows.getByRole('link', { name: 'Zoe' }).click();
  await expect(page).toHaveURL(/\/users\/[0-9a-f-]{36}$/);
  await expect(page.getByRole('heading', { level: 1 })).toContainText(`Zoe ${lastName}`);

  await page.getByRole('button', { name: 'Delete' }).click();
  await page.locator('wx-confirm-dialog').getByRole('button', { name: 'Delete' }).click();
  await expect(page).toHaveURL(/\/users(\?|$)/);
});

test('a user who still has products cannot be deleted', async ({ page, signedIn, apiFailures }) => {
  apiFailures.allow(409, /^\/api\/users\/[0-9a-f-]{36}$/);
  const token = await accessToken(page.request);
  const created = await page.request.post('/api/products', {
    headers: { Authorization: `Bearer ${token}` },
    data: { name: 'Lamp', description: 'Desk lamp' },
  });
  expect(created.status()).toBe(201);

  await page.goto(`/users?f.first_name=${encodeURIComponent(signedIn.firstName)}`);
  const row = page.locator('wx-data-table tbody tr', { hasText: signedIn.firstName });
  await row.getByRole('button', { name: 'Delete' }).click();
  const dialog = page.locator('wx-confirm-dialog');
  await dialog.getByRole('button', { name: 'Delete' }).click();
  await expect(dialog).toContainText('This user still has products: delete them first.');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toBeHidden();
});
