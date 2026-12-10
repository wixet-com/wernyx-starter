import { accessToken, expect, test } from './fixtures';

test('the browser checks the contract rules before sending anything', async ({
  page,
  signedIn: _,
}) => {
  const sent: string[] = [];
  page.on('request', (request) => {
    if (request.url().includes('/api/') && request.method() !== 'GET')
      sent.push(`${request.method()} ${request.url()}`);
  });

  await page.getByRole('button', { name: 'New product' }).click();
  const drawer = page.locator('app-product-drawer');
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer.getByText('Required.')).toHaveCount(2);

  await drawer.getByLabel('Name').fill('x'.repeat(101));
  await expect(drawer.getByText('At most 100 characters.')).toBeVisible();
  expect(sent).toEqual([]);
});

test('the server reports limits in params and never lets responses be cached', async ({
  page,
  signedIn: _,
}) => {
  const token = await accessToken(page.request);
  expect(token).not.toBeNull();
  const headers = { Authorization: `Bearer ${token}` };

  const invalid = await page.request.post('/api/products', {
    headers,
    data: { name: 'x'.repeat(101), description: 'd' },
  });
  expect(invalid.status()).toBe(422);
  expect(invalid.headers()['cache-control']).toBe('no-store');
  expect(await invalid.json()).toMatchObject({
    errors: { name: [{ code: 'length', params: { min: 1, max: 100 } }] },
  });

  const list = await page.request.get('/api/products', { headers });
  expect(list.status()).toBe(200);
  expect(list.headers()['cache-control']).toBe('no-store');
});

test('create, open, edit and list a product', async ({ page, signedIn: _ }) => {
  await page.getByRole('button', { name: 'New product' }).click();
  const drawer = page.locator('app-product-drawer');
  await drawer.getByLabel('Name').fill('Lamp');
  await drawer.getByLabel('Description').fill('Desk lamp\nWith a dimmer.');
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer).toBeHidden();

  const table = page.locator('wx-data-table');
  await table.getByRole('link', { name: 'Lamp' }).click();
  await expect(page).toHaveURL(/\/products\/[0-9a-f-]{36}$/);
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Lamp');
  // The description keeps its line break, stored by the API and shown by the page.
  await expect(page.locator('dt:text-is("Description") + dd')).toHaveJSProperty(
    'innerText',
    'Desk lamp\nWith a dimmer.',
  );

  await page.getByRole('button', { name: 'Edit' }).click();
  await drawer.getByLabel('Name').fill('Reading lamp');
  const patch = page.waitForRequest((request) => request.method() === 'PATCH');
  await drawer.getByRole('button', { name: 'Save' }).click();
  // Only the changed field is sent.
  expect((await patch).postDataJSON()).toEqual({ name: 'Reading lamp' });
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Reading lamp');

  await page.locator('wx-breadcrumbs').getByRole('link', { name: 'Products' }).click();
  await expect(table).toContainText('Reading lamp');

  await page.getByRole('link', { name: 'Account' }).click();
  await expect(page.locator('wx-kpi')).toContainText('1');
  await expect(
    page.locator('app-account-page').getByRole('link', { name: 'Reading lamp' }),
  ).toBeVisible();
});

test('duplicate a product and open the copy', async ({ page, signedIn: _ }) => {
  await page.getByRole('button', { name: 'New product' }).click();
  const drawer = page.locator('app-product-drawer');
  await drawer.getByLabel('Name').fill('Chair');
  await drawer.getByLabel('Description').fill('Oak chair');
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer).toBeHidden();

  await page.locator('wx-data-table').getByRole('link', { name: 'Chair' }).click();
  await expect(page).toHaveURL(/\/products\/[0-9a-f-]{36}$/);
  const original = page.url();

  const created = page.waitForResponse(
    (response) => response.request().method() === 'POST' && response.url().endsWith('/duplicate'),
  );
  await page.getByRole('button', { name: 'Duplicate' }).click();
  expect((await created).status()).toBe(201);

  // The page moves to the copy: another id, the same fields.
  await expect(page).not.toHaveURL(original);
  await expect(page).toHaveURL(/\/products\/[0-9a-f-]{36}$/);
  await expect(page.getByText('Product duplicated. This is the copy.')).toBeVisible();
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Chair');
  await expect(page.getByText('Oak chair')).toBeVisible();

  await page.locator('wx-breadcrumbs').getByRole('link', { name: 'Products' }).click();
  await expect(page.locator('wx-data-table').getByRole('link', { name: 'Chair' })).toHaveCount(2);
});
