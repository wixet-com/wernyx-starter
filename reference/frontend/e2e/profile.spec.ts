import { expect, test } from './fixtures';

const BIO = 'Woodworker based in Madrid.\n\nOak and walnut.';

test('the profile shows and saves the bio and the language', async ({ page, signedIn: _ }) => {
  await page.getByRole('link', { name: 'Account' }).click();
  const profile = page.locator('section[aria-labelledby="account-profile"]');
  await expect(profile.locator('dl')).toBeVisible();

  await profile.getByRole('button', { name: 'Edit profile' }).click();
  const drawer = page.locator('app-profile-drawer');
  await drawer.getByLabel('Bio').fill(BIO);
  await drawer.getByLabel('Language').selectOption('es');
  const patch = page.waitForRequest((request) => request.method() === 'PATCH');
  await drawer.getByRole('button', { name: 'Save' }).click();
  expect((await patch).postDataJSON()).toEqual({ bio: BIO, language: 'es' });
  await expect(drawer).toBeHidden();
  // innerText follows the CSS: the line breaks are kept on screen, not folded into spaces.
  const bio = profile.locator('dt:text-is("Bio") + dd');
  await expect(bio).toHaveJSProperty('innerText', BIO);
  await expect(profile).toContainText('Español');

  // Stored by the API, line breaks included, not only in the page.
  await page.reload();
  await expect(bio).toHaveJSProperty('innerText', BIO);
  await expect(profile).toContainText('Español');
});

test('a tab in the bio is rejected by the API with its own text', async ({
  page,
  signedIn: _,
  failures,
}) => {
  failures.api(422, /^\/api\/me\/profile$/);
  await page.getByRole('link', { name: 'Account' }).click();
  await page.getByRole('button', { name: 'Edit profile' }).click();
  const drawer = page.locator('app-profile-drawer');
  // A pasted tab: the Tab key itself moves the focus.
  await drawer.getByLabel('Bio').fill('Oak\tand walnut');
  const response = page.waitForResponse((r) => r.request().method() === 'PATCH');
  await drawer.getByRole('button', { name: 'Save' }).click();
  expect((await response).status()).toBe(422);
  await expect(drawer).toContainText('Contains characters that are not allowed, such as tabs.');
});

test('the bio is limited to 500 characters before sending', async ({ page, signedIn: _ }) => {
  await page.getByRole('link', { name: 'Account' }).click();
  await page.getByRole('button', { name: 'Edit profile' }).click();
  const drawer = page.locator('app-profile-drawer');
  await drawer.getByLabel('Bio').fill('x'.repeat(501));

  let sent = false;
  page.on('request', (request) => {
    if (request.method() === 'PATCH') sent = true;
  });
  await drawer.getByRole('button', { name: 'Save' }).click();
  await expect(drawer).toContainText('At most 500 characters.');
  expect(sent).toBe(false);
});
