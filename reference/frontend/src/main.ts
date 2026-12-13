import { bootstrapApplication } from '@angular/platform-browser';
import { isErrorCaptured } from '@wernyx/monitoring';
import { App } from './app/app';
import { appConfig } from './app/app.config';
import { reportBootstrapFailure } from './app/monitoring';

bootstrapApplication(App, appConfig).catch((error: unknown) => {
  console.error(error);
  // Angular gives some start-up errors to the ErrorHandler, which already reported them.
  if (!isErrorCaptured(error)) void reportBootstrapFailure(error);
});
