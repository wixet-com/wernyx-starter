import { Component } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslatePipe, WxButton, WxEmptyState } from '@wernyx/ui';

@Component({
  selector: 'app-not-found',
  imports: [RouterLink, TranslatePipe, WxButton, WxEmptyState],
  template: `
    <wx-empty-state [heading]="'app.notFound' | t">
      <a wxButton appearance="secondary" routerLink="/">{{ 'app.goHome' | t }}</a>
    </wx-empty-state>
  `,
})
export class NotFoundPage {}
