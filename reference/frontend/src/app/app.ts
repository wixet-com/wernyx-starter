import { Component, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { WxAuthSession } from '@wernyx/auth';
import { TranslatePipe, WxNotification, WxToasterOutlet } from '@wernyx/ui';

@Component({
  selector: 'app-root',
  imports: [RouterOutlet, TranslatePipe, WxNotification, WxToasterOutlet],
  template: `
    <!-- While the session is unknown (or the user is changing), no screen is painted. -->
    @if (!auth.ready()) {
      <main class="grid min-h-dvh place-items-center bg-background p-6">
        <wx-notification role="status">{{ 'app.preparing' | t }}</wx-notification>
      </main>
    }
    <div [hidden]="!auth.ready()"><router-outlet /></div>
    <wx-toaster />
  `,
})
export class App {
  protected readonly auth = inject(WxAuthSession);
}
