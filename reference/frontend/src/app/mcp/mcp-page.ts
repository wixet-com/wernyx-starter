import { HttpClient } from '@angular/common/http';
import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { injectQuery } from '@tanstack/angular-query-experimental';
import { apiErrorKey } from '@wernyx/api';
import {
  I18n,
  TranslatePipe,
  WX_TABS,
  WxButton,
  WxCard,
  WxCodeBlock,
  WxNotification,
  WxPageHeader,
  WxResourceHeader,
} from '@wernyx/ui';
import { lastValueFrom } from 'rxjs';

/** Name the server gets in the agent's configuration. */
const SERVER = 'wernyx-reference';

/** What this page reads of the protected resource metadata (RFC 9728). */
interface McpMetadata {
  /** The public address of the MCP endpoint (`MCP_RESOURCE_URL`). */
  readonly resource: string;
}

/**
 * How to connect an agent to this API's MCP server. The address is the one the API publishes in its
 * OAuth metadata, so the commands are right in every environment; the route is part of the MCP
 * protocol, not of the OpenAPI contract, so there is no generated function for it.
 *
 * No credentials here: the agent gets its own token with OAuth. The session's token does not work
 * with MCP (another audience).
 */
@Component({
  selector: 'app-mcp-page',
  host: { class: 'grid gap-8' },
  imports: [
    RouterLink,
    TranslatePipe,
    WX_TABS,
    WxButton,
    WxCard,
    WxCodeBlock,
    WxNotification,
    WxPageHeader,
    WxResourceHeader,
  ],
  template: `
    <wx-page-header [heading]="'mcp.title' | t" [description]="'mcp.description' | t" />

    @if (metadata.isError()) {
      <wx-notification tone="danger" [heading]="'mcp.loadError' | t">
        {{ loadError() }}
        <button wxButton appearance="secondary" size="s" (click)="metadata.refetch()">
          {{ 'ui.table.retry' | t }}
        </button>
      </wx-notification>
    } @else if (setup(); as setup) {
      <section class="grid gap-4" aria-labelledby="mcp-server">
        <wx-resource-header
          headingId="mcp-server"
          [heading]="'mcp.server' | t"
          [description]="'mcp.serverDescription' | t"
        />
        <wx-code-block language="url" [label]="'mcp.url' | t" [code]="setup.url" />
      </section>

      <section class="grid gap-4" aria-labelledby="mcp-setup">
        <wx-resource-header
          headingId="mcp-setup"
          [heading]="'mcp.setup' | t"
          [description]="'mcp.setupDescription' | t"
        />
        <div ngTabs class="grid grid-cols-1">
          <div
            ngTabList
            wxTabList
            class="justify-self-start"
            selectedTab="claude"
            [attr.aria-label]="'mcp.clients' | t"
          >
            <button ngTab wxTab value="claude">Claude Code</button>
            <button ngTab wxTab value="codex">Codex</button>
            <button ngTab wxTab value="opencode">OpenCode</button>
            <button ngTab wxTab value="other">{{ 'mcp.other' | t }}</button>
          </div>
          <div ngTabPanel wxTabPanel value="claude">
            <ng-template ngTabContent>
              <wx-code-block language="bash" [code]="setup.claude" />
              <p class="m-0 mt-3 text-sm text-fg-muted">{{ 'mcp.claudeHint' | t }}</p>
            </ng-template>
          </div>
          <div ngTabPanel wxTabPanel value="codex">
            <ng-template ngTabContent>
              <wx-code-block language="bash" [code]="setup.codex" />
              <p class="m-0 mt-3 text-sm text-fg-muted">{{ 'mcp.codexHint' | t }}</p>
            </ng-template>
          </div>
          <div ngTabPanel wxTabPanel value="opencode">
            <ng-template ngTabContent>
              <wx-code-block language="bash" [code]="setup.opencode" />
              <p class="m-0 mt-3 text-sm text-fg-muted">{{ 'mcp.opencodeHint' | t }}</p>
            </ng-template>
          </div>
          <div ngTabPanel wxTabPanel value="other">
            <ng-template ngTabContent>
              <wx-code-block language="json" [code]="setup.json" />
              <p class="m-0 mt-3 text-sm text-fg-muted">{{ 'mcp.otherHint' | t }}</p>
            </ng-template>
          </div>
        </div>
      </section>

      <section aria-labelledby="mcp-authorize">
        <wx-resource-header
          headingId="mcp-authorize"
          [heading]="'mcp.authorize' | t"
          [description]="'mcp.authorizeDescription' | t"
        />
      </section>

      <section class="grid gap-4" aria-labelledby="mcp-try">
        <wx-resource-header
          headingId="mcp-try"
          [heading]="'mcp.tryIt' | t"
          [description]="'mcp.tryItDescription' | t"
        />
        <wx-card class="block p-6">
          <ul class="m-0 grid list-none gap-3 p-0 text-sm">
            <li>{{ 'mcp.promptWhoami' | t }}</li>
            <li>{{ 'mcp.promptCreate' | t }}</li>
            <li>{{ 'mcp.promptList' | t }}</li>
          </ul>
        </wx-card>
        <a
          wxButton
          appearance="secondary"
          size="s"
          class="justify-self-start"
          routerLink="/products"
          >{{ 'mcp.seeProducts' | t }}</a
        >
      </section>

      <wx-notification tone="info" role="none" [heading]="'mcp.restartHeading' | t">{{
        'mcp.restart' | t
      }}</wx-notification>
    } @else {
      <p class="m-0 text-sm text-fg-muted">{{ 'ui.table.loading' | t }}</p>
    }
  `,
})
export class McpPage {
  private readonly http = inject(HttpClient);
  private readonly i18n = inject(I18n);

  protected readonly metadata = injectQuery(() => ({
    queryKey: ['mcpMetadata'],
    queryFn: () =>
      lastValueFrom(this.http.get<McpMetadata>('/api/.well-known/oauth-protected-resource/mcp')),
  }));
  protected readonly loadError = computed(() => this.i18n.t(apiErrorKey(this.metadata.error())));

  protected readonly setup = computed(() => {
    const url = this.metadata.data()?.resource;
    if (!url) return undefined;
    return {
      url,
      claude: `claude mcp add --transport http ${SERVER} ${url}\nclaude mcp login ${SERVER}`,
      codex: `codex mcp add ${SERVER} --url ${url}`,
      opencode: `opencode mcp add ${SERVER} --url ${url}\nopencode mcp auth ${SERVER}`,
      json: JSON.stringify({ mcpServers: { [SERVER]: { type: 'http', url } } }, null, 2),
    };
  });
}
