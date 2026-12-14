import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './e2e',
  outputDir: '../artifacts/playwright/test-results',
  reporter: [
    ['list'],
    ['html', { outputFolder: '../artifacts/playwright/report', open: 'never' }],
  ],
  use: {
    baseURL: process.env['WERNYX_APP_URL'] ?? 'http://127.0.0.1:4200',
    locale: 'en-US',
    trace: 'retain-on-failure',
  },
});
