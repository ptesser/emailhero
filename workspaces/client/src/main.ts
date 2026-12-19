import { bootstrapApplication } from '@angular/platform-browser';
import { appConfig } from './app/app.config';
import { App } from './app/app';
import { startRedirect } from './app/core/language';

const redirect = startRedirect(location.pathname, localStorage, navigator.languages);
if (redirect) {
  location.replace(redirect);
} else {
  bootstrapApplication(App, appConfig).catch((error) => console.error(error));
}
