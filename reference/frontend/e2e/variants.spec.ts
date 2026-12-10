import type { APIRequestContext } from '@playwright/test';
import { accessToken, expect, test } from './fixtures';

/** Creates a product through the API, as the signed-in user, and returns its id. */
async function createProduct(request: APIRequestContext, name: string): Promise<string> {
  const token = await accessToken(request);
  const created = await request.post('/api/products', {
    headers: { Authorization: `Bearer ${token}` },
    data: { name, description: `${name} for the variants tests` },
  });
  expect(created.status()).toBe(201);
  return ((await created.json()) as { id: string }).id;
}

test('add, open, edit and delete a variant of a product', async ({ page, signedIn: _ }) => {
  const productId = await createProduct(page.request, 'Desk');
  await page.goto(`/products/${productId}`);
  const variants = page.locator('app-product-variants');
  await expect(variants).toContainText('This product has no variants');

  await variants.getByRole('button', { name: 'New variant' }).click();
  const drawer = page.locator('app-variant-drawer');
  await drawer.getByLabel('Name').fill('Oak');
  await drawer.getByLabel('Price in cents').fill('125050');
  await expect(drawer).toContainText('Shown as 1,250.50.');
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer).toBeHidden();
  await expect(variants.locator('wx-data-table')).toContainText('1,250.50');

  await variants.getByRole('link', { name: 'Oak' }).click();
  await expect(page).toHaveURL(/\/variants\/[0-9a-f-]{36}$/);
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Oak');
  await expect(page.locator('wx-breadcrumbs')).toContainText('Desk');

  await page.getByRole('button', { name: 'Edit' }).click();
  await drawer.getByLabel('Price in cents').fill('99');
  const patch = page.waitForRequest((request) => request.method() === 'PATCH');
  await drawer.getByRole('button', { name: 'Save' }).click();
  // Only the changed field is sent.
  expect((await patch).postDataJSON()).toEqual({ price_cents: 99 });
  await expect(page.locator('app-variant-page dl')).toContainText('0.99');

  await page.getByRole('button', { name: 'Delete' }).click();
  await page.locator('wx-confirm-dialog').getByRole('button', { name: 'Delete' }).click();
  await expect(page).toHaveURL(new RegExp(`/products/${productId}$`));
  await expect(variants).toContainText('This product has no variants');
});

test('the browser checks the price before sending it', async ({ page, signedIn: _ }) => {
  const productId = await createProduct(page.request, 'Shelf');
  await page.goto(`/products/${productId}`);
  await page.getByRole('button', { name: 'New variant' }).click();
  const drawer = page.locator('app-variant-drawer');
  await drawer.getByLabel('Name').fill('Pine');
  await drawer.getByLabel('Price in cents').fill('-1');

  let sent = false;
  page.on('request', (request) => {
    if (request.method() === 'POST' && request.url().includes('/variants')) sent = true;
  });
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer).toContainText('Minimum 0.');
  expect(sent).toBe(false);
});

test('a product with variants offers to delete them first', async ({
  page,
  signedIn: _,
  failures,
}) => {
  failures.api(409, /^\/api\/products\/[0-9a-f-]{36}$/);
  const productId = await createProduct(page.request, 'Table');
  const token = await accessToken(page.request);
  for (const name of ['Small', 'Large']) {
    const created = await page.request.post(`/api/products/${productId}/variants`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { name, price_cents: 1000 },
    });
    expect(created.status()).toBe(201);
  }

  await page.goto(`/products/${productId}`);
  await page.getByRole('button', { name: 'Delete' }).first().click();
  const dialog = page.locator('wx-confirm-dialog');
  const refused = page.waitForResponse(
    (response) => response.request().method() === 'DELETE' && response.url().endsWith(productId),
  );
  await dialog.getByRole('button', { name: 'Delete' }).click();
  expect((await refused).status()).toBe(409);

  // The API said `in_use`: the next dialog offers to delete the variants and then the product.
  await expect(dialog).toContainText('Delete “Table” and its variants?');
  await dialog.getByRole('button', { name: 'Delete all' }).click();
  await expect(page).toHaveURL(/\/products(\?|$)/);
  await expect(page.getByText('Product deleted.')).toBeVisible();

  const gone = await page.request.get(`/api/products/${productId}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  expect(gone.status()).toBe(404);
});
