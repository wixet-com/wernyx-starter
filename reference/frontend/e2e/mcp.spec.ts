import { createHash, randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import type { APIRequestContext, Page } from '@playwright/test';
import { expect, test } from './fixtures';

/** The address of the MCP server, as the page shows it. */
async function serverUrl(page: Page): Promise<string> {
  await page.getByRole('link', { name: 'MCP' }).click();
  return page.getByLabel('Server address').innerText();
}

/**
 * What an agent does with the address: discovery, registration, PKCE and the code exchange.
 * `request` is the agent, a process without the browser's cookies; `page` is the user's browser.
 */
async function authorize(
  page: Page,
  request: APIRequestContext,
  resource: string,
  answer: 'Allow' | 'Deny',
) {
  const challenge = await request.post(resource, { data: {} });
  expect(challenge.status()).toBe(401);
  const metadataUrl = /resource_metadata="([^"]+)"/.exec(challenge.headers()['www-authenticate']!);
  const metadata = await (await request.get(metadataUrl![1]!)).json();
  expect(metadata.resource).toBe(resource);
  const issuer = metadata.authorization_servers[0];
  const server = await (
    await request.get(`${issuer}/.well-known/oauth-authorization-server`)
  ).json();

  const callback = createServer((_, response) => response.end('Done'));
  await new Promise<void>((resolve) => callback.listen(0, '127.0.0.1', resolve));
  try {
    const redirectUri = `http://127.0.0.1:${(callback.address() as AddressInfo).port}/callback`;
    const registration = await request.post(server.registration_endpoint, {
      data: {
        client_name: 'Playwright agent',
        redirect_uris: [redirectUri],
        grant_types: ['authorization_code', 'refresh_token'],
        response_types: ['code'],
        token_endpoint_auth_method: 'none',
      },
    });
    expect(registration.ok(), await registration.text()).toBe(true);
    const { client_id } = await registration.json();

    const verifier = randomBytes(32).toString('base64url');
    const url = new URL(server.authorization_endpoint);
    url.search = new URLSearchParams({
      response_type: 'code',
      client_id,
      redirect_uri: redirectUri,
      scope: 'mcp:read mcp:write',
      state: 'e2e',
      resource,
      code_challenge: createHash('sha256').update(verifier).digest('base64url'),
      code_challenge_method: 'S256',
    }).toString();
    await page.goto(url.toString());
    await expect(page.getByText('Playwright agent wants to read and change')).toBeVisible();
    await page.getByRole('button', { name: answer }).click();
    await page.waitForURL(/\/callback\?/);
    const result = new URL(page.url()).searchParams;
    const code = result.get('code');
    if (!code) return { error: result.get('error') };

    const token = await request.post(server.token_endpoint, {
      form: {
        grant_type: 'authorization_code',
        client_id,
        code,
        redirect_uri: redirectUri,
        code_verifier: verifier,
        resource,
      },
    });
    expect(token.ok(), 'code exchange').toBe(true);
    return { token: (await token.json()).access_token as string };
  } finally {
    callback.close();
  }
}

async function callTool(
  request: APIRequestContext,
  resource: string,
  token: string | undefined,
  name: string,
  args: Record<string, unknown>,
) {
  const response = await request.post(resource, {
    headers: {
      Authorization: `Bearer ${token}`,
      Accept: 'application/json, text/event-stream',
      'MCP-Protocol-Version': '2025-06-18',
    },
    data: { jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name, arguments: args } },
  });
  expect(response.ok(), await response.text()).toBe(true);
  const { result } = await response.json();
  expect(result.isError ?? false, JSON.stringify(result)).toBe(false);
  return result.structuredContent;
}

test('an agent connects with the address of the MCP page and works as the signed-in user', async ({
  page,
  request,
  signedIn,
}) => {
  const resource = await serverUrl(page);
  await expect(page.getByLabel('bash code')).toContainText(
    `claude mcp add --transport http wernyx-reference ${resource}`,
  );
  await page.getByRole('tab', { name: 'Codex' }).click();
  await expect(page.getByLabel('bash code')).toContainText(`--url ${resource}`);
  await page.getByRole('tab', { name: 'OpenCode' }).click();
  await expect(page.getByLabel('bash code')).toContainText(
    `opencode mcp add wernyx-reference --url ${resource}`,
  );
  const app = page.url();

  const { token } = await authorize(page, request, resource, 'Allow');
  const user = await callTool(request, resource, token, 'whoami', {});
  expect(user.email).toBe(signedIn.email);
  await callTool(request, resource, token, 'create_product', {
    name: 'Agent lamp',
    description: 'Created over MCP',
  });

  await page.goto(app);
  await page.getByRole('link', { name: 'See the result in Products' }).click();
  await expect(page.getByRole('link', { name: 'Agent lamp' })).toBeVisible();
});

test('denying the authorization gives the agent no code', async ({
  page,
  request,
  signedIn: _,
}) => {
  const app = page.url();
  const { token, error } = await authorize(page, request, await serverUrl(page), 'Deny');
  expect(token).toBeUndefined();
  expect(error).toBe('access_denied');
  await page.goto(app);
});
