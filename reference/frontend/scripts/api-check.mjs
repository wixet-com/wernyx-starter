/*
 * Fails if the generated client (`apps/example/src/api/`) is not what `pnpm api:generate` (orval,
 * wixet-api-lists and wixet-api-forms) produces from `apps/example/openapi.json`: someone edited it by
 * hand or forgot to regenerate.
 *
 *   pnpm api:check
 *
 * It regenerates and compares file by file, so it does not depend on git (it also works before the
 * first commit and catches added or removed files). The regenerated client stays on disk.
 */
import { execFileSync } from 'node:child_process';
import { readdir, readFile } from 'node:fs/promises';
import { join, relative } from 'node:path';

const generated = 'apps/example/src/api';

async function snapshot(dir) {
  const files = new Map();
  for (const entry of await readdir(dir, { recursive: true, withFileTypes: true }).catch(
    () => [],
  )) {
    if (!entry.isFile()) continue;
    const path = join(entry.parentPath, entry.name);
    files.set(relative(dir, path), await readFile(path, 'utf8'));
  }
  return files;
}

const before = await snapshot(generated);
execFileSync('pnpm', ['run', '--silent', 'api:generate'], {
  stdio: ['ignore', 'ignore', 'inherit'],
});
const after = await snapshot(generated);

const changed = [...new Set([...before.keys(), ...after.keys()])]
  .filter((file) => before.get(file) !== after.get(file))
  .sort();

if (changed.length) {
  console.error(
    `The generated client was out of date (now regenerated); review and keep the change:`,
  );
  for (const file of changed) {
    const state = !before.has(file) ? 'added' : !after.has(file) ? 'removed' : 'changed';
    console.error(`  ${state}: ${join(generated, file)}`);
  }
  process.exit(1);
}
console.log(`The generated client is up to date (${after.size} files).`);
