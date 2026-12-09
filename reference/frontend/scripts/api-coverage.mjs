/*
 * Keeps the example app in step with the API: every operation of `apps/example/openapi.json` must be
 * used by the app through its generated function (`list_products` → `injectListProducts`).
 *
 *   pnpm api:coverage
 *
 * When wx-api-example adds an operation, `pnpm api:pull && pnpm api:generate` brings it in and this
 * check fails until a screen uses it. An operation the app deliberately leaves out goes in `SKIPPED`
 * with the reason.
 */
import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';

const contractPath = 'apps/example/openapi.json';
const appDir = 'apps/example/src/app';

/** operationId → reason it is not in the example. Empty: the example covers the whole API. */
const SKIPPED = {};

const METHODS = ['get', 'put', 'post', 'delete', 'patch', 'head', 'options'];
const contract = JSON.parse(await readFile(contractPath, 'utf8'));
const operations = Object.entries(contract.paths ?? {}).flatMap(([path, item]) =>
  METHODS.filter((method) => item[method]?.operationId).map((method) => ({
    id: item[method].operationId,
    route: `${method.toUpperCase()} ${path}`,
  })),
);

/** orval names the Angular Query function after the operationId: `delete_me` → `injectDeleteMe`. */
const functionName = (operationId) =>
  'inject' +
  operationId
    .split(/[^a-zA-Z0-9]+/)
    .filter(Boolean)
    .map((part) => part[0].toUpperCase() + part.slice(1))
    .join('');

let source = '';
for (const entry of await readdir(appDir, { recursive: true, withFileTypes: true })) {
  if (entry.isFile() && entry.name.endsWith('.ts') && !entry.name.endsWith('.spec.ts')) {
    source += await readFile(join(entry.parentPath, entry.name), 'utf8');
  }
}

const unknownSkips = Object.keys(SKIPPED).filter(
  (id) => !operations.some((operation) => operation.id === id),
);
const missing = operations.filter(
  (operation) =>
    !(operation.id in SKIPPED) &&
    !new RegExp(`\\b${functionName(operation.id)}\\s*[(<]`).test(source),
);

if (unknownSkips.length)
  console.error(`SKIPPED lists operations that no longer exist: ${unknownSkips.join(', ')}`);
if (missing.length) {
  console.error('Operations of the contract that the example app does not use:');
  for (const operation of missing)
    console.error(`  ${operation.route} (${operation.id} → ${functionName(operation.id)})`);
}
if (unknownSkips.length || missing.length) process.exit(1);
console.log(
  `The example app uses all ${operations.length - Object.keys(SKIPPED).length} operations of the contract.`,
);
