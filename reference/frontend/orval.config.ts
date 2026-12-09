import { defineConfig } from 'orval';

/*
 * API client generated from its OpenAPI contract (copy in openapi.json, see `pnpm api:pull`).
 * Not edited by hand: `pnpm api:generate` rebuilds it and `pnpm api:check` verifies it is up to date.
 *
 * - endpoints/: one `injectX` function per operation over TanStack Query and HttpClient (so requests
 *   go through the @wixet/api interceptor: base URL, token and ApiError).
 * - model/: request and response types.
 *
 * No runtime schemas (zod): the types already check the contract at compile time, and validating
 * responses would reject compatible backend changes (see wx-angular docs/decisions/0005). The server validates
 * bodies and its 422 errors go to the form fields. What lists accept (`list-queries.ts`) is generated
 * next to this client by `wixet-api-lists` from the same document.
 *
 * `baseUrl: '/api'` is the prefix that `provideWixetApi` recognizes; it is not the API's real URL.
 */
export default defineConfig({
  api: {
    input: { target: './openapi.json' },
    output: {
      target: './src/api/endpoints/index.ts',
      schemas: './src/api/model',
      client: 'angular-query',
      mode: 'tags-split',
      baseUrl: '/api',
      clean: true,
      prettier: true,
    },
  },
});
