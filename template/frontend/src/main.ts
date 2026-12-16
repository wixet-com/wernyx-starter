import { ChangeDetectionStrategy, Component } from '@angular/core';
import { bootstrapApplication } from '@angular/platform-browser';

@Component({
  selector: 'app-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '<main><h1>wernyx-app-template</h1></main>',
})
class App {}

bootstrapApplication(App).catch((error: unknown) => console.error(error));
