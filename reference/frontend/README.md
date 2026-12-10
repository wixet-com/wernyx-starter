# wx-angular-example

Reference app for [wx-angular](../wx-angular) against [wx-api-example](../wx-api-example): it is to wx-angular what wx-api-example is to wx-api. It uses every operation of the API's contract (products and their variants, users, the account and its profile), signs in with Better Auth and reports errors to Sentry, all through the `@wixet/*` libraries.

To start an app of your own, follow wx-angular's [`docs/new-app.md`](../wx-angular/docs/new-app.md) and copy from here.

## Requirements

- Node.js `^22.22.3 || ^24.15.0` and pnpm 11.
- [wx-angular](../wx-angular) checked out next to this repository: the libraries are installed from its `dist/`.
- To run it: wx-api-example and Better Auth ([docs/development.md](docs/development.md)).

## Scripts

```sh
pnpm libs           # builds the libraries in ../wx-angular and installs them (after cloning and after each change there)
pnpm hooks          # once after cloning: enables the commit-msg hook (CONTRIBUTING.md)
pnpm start          # the app on http://localhost:4200 (needs the API and Better Auth: docs/development.md)
pnpm check          # format, types, generated client, API coverage, tests, build and authorship
```

| Script                              | What it does                                                                                                                                                                                        |
| ----------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm libs`                         | `pnpm build:libs` in `../wx-angular`, then `pnpm install`, which copies the new build into `node_modules`.                                                                                          |
| `pnpm api:pull`                     | Copies the contract from `../wx-api-example/contract/openapi.json` (or `OPENAPI_SOURCE`, a path or URL).                                                                                            |
| `pnpm api:generate`                 | Regenerates the client (`src/api/`) with orval, `list-queries.ts` with `wixet-api-lists` and `body-rules.ts` with `wixet-api-forms`. Never edited by hand.                                          |
| `pnpm api:check`                    | Fails if the generated client is not up to date with `openapi.json`.                                                                                                                                |
| `pnpm api:coverage`                 | Fails if an operation of the contract is not used by any screen.                                                                                                                                    |
| `pnpm api:outdated`                 | Fails if `openapi.json` differs from the API's contract (same source as `api:pull`).                                                                                                                |
| `pnpm test` / `pnpm typecheck`      | Vitest / `tsc` for the specs and `e2e/`.                                                                                                                                                            |
| `pnpm format` / `pnpm format:check` | Formats the repository with Prettier / fails if a file is not formatted (part of `pnpm check`). The generated client and the contract are left out (`.prettierignore`).                             |
| `pnpm authorship`                   | Checks the authorship policy on every commit of the branch.                                                                                                                                         |
| `pnpm e2e`                          | Playwright suite (`e2e/`) against the real API and Better Auth; needs `DATABASE_URL` ([docs/development.md](docs/development.md#end-to-end-tests)). `pnpm e2e:install` downloads its Chromium once. |

## License

MIT, like wx-angular ([LICENSE](LICENSE)).
