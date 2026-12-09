/*
 * Updates the app's copy of the OpenAPI contract (`apps/example/openapi.json`).
 *
 *   pnpm api:pull                                    ← ../wx-api-example/contract/openapi.json
 *   OPENAPI_SOURCE=http://localhost:3000/openapi.json pnpm api:pull
 *   pnpm api:outdated                                ← same source, only compares (exit 1 if it differs)
 *
 * The copy is versioned with the app: the generated client depends on it and a code review shows
 * what changed in the API. Then run `pnpm api:generate`.
 */
import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';

const source = process.env.OPENAPI_SOURCE ?? '../wx-api-example/contract/openapi.json';
const target = resolve(process.env.OPENAPI_TARGET ?? 'apps/example/openapi.json');

async function load(from) {
  if (/^https?:\/\//.test(from)) {
    const response = await fetch(from, { signal: AbortSignal.timeout(10_000) });
    if (!response.ok) throw new Error(`${from} answered ${response.status}`);
    return response.text();
  }
  return readFile(resolve(from), 'utf8');
}

const text = await load(source);
const contract = JSON.parse(text);
if (typeof contract.openapi !== 'string' || typeof contract.paths !== 'object') {
  throw new Error(`${source} is not an OpenAPI document`);
}
const copy = `${JSON.stringify(contract, null, 2)}\n`;
const name = `${contract.info?.title ?? ''} ${contract.info?.version ?? ''}`.trim();

if (process.argv.includes('--check')) {
  const current = await readFile(target, 'utf8').catch(() => '');
  if (current !== copy) {
    console.error(
      `${target} differs from ${source} (${name}). Run \`pnpm api:pull && pnpm api:generate\`.`,
    );
    process.exit(1);
  }
  console.log(`${target} is up to date with ${source} (${name}).`);
} else {
  await writeFile(target, copy);
  console.log(`Contract ${name} copied to ${target}`);
}
