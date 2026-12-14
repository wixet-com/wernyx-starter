# Reference frontend

The frontend of wernyx-starter's reference application: the reference app for the `@wernyx/*` libraries of [wernyx-angular](https://github.com/wixet-com/wernyx-angular) against the [reference backend](../backend) (package `wernyx-reference`), as the reference backend is for wernyx and wernyx-resource. It uses every operation of the API's contract (products and their variants, users, the account and its profile), signs in with Better Auth and reports errors to Sentry, all through the `@wernyx/*` libraries.

To start an application of your own, run `./new-app <name>` from the wernyx-starter root ([guide](../../docs/new-application.md)) and copy patterns from here; wernyx-angular's [`docs/new-app.md`](https://github.com/wixet-com/wernyx-angular/blob/main/docs/new-app.md) covers its libraries.

## Requirements

- Node.js `^22.22.3 || ^24.15.0` and pnpm 11.
- [wernyx-angular](https://github.com/wixet-com/wernyx-angular), fetched into `.wernyx/wernyx-angular` by `./dev prepare` (from the wernyx-starter root) at the commit pinned in `tooling/dependencies.lock`: the libraries are installed from its `dist/`.
- To run it: the reference backend and Better Auth ([docs/development.md](docs/development.md)), or `./dev reference up` from the wernyx-starter root, which starts all of them.

## Scripts

```sh
pnpm libs           # builds the libraries in ../.wernyx/wernyx-angular and installs them (after `./dev prepare` and after each change there)
pnpm hooks          # once per clone: enables the commit-msg hook in the wernyx-starter root's .githooks (CONTRIBUTING.md)
pnpm start          # the app on http://localhost:4200 (needs the API and Better Auth: docs/development.md)
pnpm check          # format, types, generated client, API coverage, tests, build and authorship
```

| Script                              | What it does                                                                                                                                                                                        |
| ----------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm libs`                         | `pnpm build:libs` in `../.wernyx/wernyx-angular`, then `pnpm install`, which copies the new build into `node_modules`.                                                                                   |
| `pnpm api:pull`                     | Copies the contract from `../backend/contract/openapi.json` (or `OPENAPI_SOURCE`, a path or URL).                                                                                                   |
| `pnpm api:generate`                 | Regenerates the client (`src/api/`) with orval, `list-queries.ts` with `wx-api-lists` and `body-rules.ts` with `wx-api-forms`. Never edited by hand.                                                |
| `pnpm api:check`                    | Fails if the generated client is not up to date with `openapi.json`.                                                                                                                                |
| `pnpm api:coverage`                 | Fails if an operation of the contract is not used by any screen.                                                                                                                                    |
| `pnpm api:outdated`                 | Fails if `openapi.json` differs from the API's contract (same source as `api:pull`).                                                                                                                |
| `pnpm test` / `pnpm typecheck`      | Vitest / `tsc` for the specs and `e2e/`.                                                                                                                                                            |
| `pnpm format` / `pnpm format:check` | Formats the repository with Prettier / fails if a file is not formatted (part of `pnpm check`). The generated client and the contract are left out (`.prettierignore`).                             |
| `pnpm authorship`                   | Checks the authorship policy on every commit of the branch.                                                                                                                                         |
| `pnpm e2e`                          | Playwright suite (`e2e/`) against the real API and Better Auth; needs `DATABASE_URL` ([docs/development.md](docs/development.md#end-to-end-tests)). `pnpm e2e:install` downloads its Chromium once. |

## License

MIT ([LICENSE](../../LICENSE), at the wernyx-starter root, with [CONTRIBUTING.md](../../CONTRIBUTING.md)).
