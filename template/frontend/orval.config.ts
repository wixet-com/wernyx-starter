import { defineConfig } from 'orval';

const contract = '../backend/contract/openapi.json';

export default defineConfig({
  api: {
    input: { target: contract },
    output: {
      target: `${process.env['WX_CLIENT_DIR'] ?? './src/api'}/client.ts`,
      client: 'angular-query',
      baseUrl: '/api',
    },
  },
});
