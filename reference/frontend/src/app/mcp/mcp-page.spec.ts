import '@angular/compiler';
import { provideZonelessChangeDetection } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { provideRouter } from '@angular/router';
import { provideWxApi } from '@wernyx/api';
import { provideI18n } from '@wernyx/ui';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { APP_EN, APP_ES } from '../messages';
import { McpPage } from './mcp-page';

const METADATA = '/api/.well-known/oauth-protected-resource/mcp';

async function render() {
  TestBed.configureTestingModule({
    providers: [
      provideZonelessChangeDetection(),
      provideRouter([]),
      provideWxApi(),
      provideHttpClientTesting(),
      provideI18n({ en: APP_EN, es: APP_ES }),
    ],
  });
  localStorage.setItem('wx-locale', 'en');
  const fixture = TestBed.createComponent(McpPage);
  await fixture.whenStable();
  const element: HTMLElement = fixture.nativeElement;
  return { fixture, http: TestBed.inject(HttpTestingController), element };
}

describe('MCP page', () => {
  afterEach(() => {
    TestBed.inject(HttpTestingController).verify();
    TestBed.resetTestingModule();
    localStorage.clear();
  });

  it('builds the commands with the address the API publishes', async () => {
    const { fixture, http, element } = await render();
    http.expectOne(METADATA).flush({ resource: 'https://api.example.com/mcp' });
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(element.textContent).toContain(
        'claude mcp add --transport http wernyx-reference https://api.example.com/mcp',
      );
    });
  });

  it('without the address it shows the error and no commands', async () => {
    const { fixture, http, element } = await render();
    http
      .expectOne(METADATA)
      .flush({ code: 'not_found', message: 'Not found' }, { status: 404, statusText: 'Not Found' });
    await vi.waitFor(async () => {
      await fixture.whenStable();
      expect(element.textContent).toContain(APP_EN.mcp.loadError);
    });
    expect(element.textContent).not.toContain('claude mcp add');
  });
});
