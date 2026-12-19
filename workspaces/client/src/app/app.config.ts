import {
  ApplicationConfig,
  inject,
  LOCALE_ID,
  provideZonelessChangeDetection,
  signal,
} from '@angular/core';
import { provideRouter, withComponentInputBinding, withHashLocation } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { provideEventPlugins } from '@taiga-ui/event-plugins';
import { TUI_ENGLISH_LANGUAGE, TUI_ITALIAN_LANGUAGE, TUI_LANGUAGE } from '@taiga-ui/i18n';
import { routes } from './app.routes';

export const appConfig: ApplicationConfig = {
  providers: [
    provideZonelessChangeDetection(),
    // the app is served from files: a reload of /it/some/page would open the English build
    provideRouter(routes, withComponentInputBinding(), withHashLocation()),
    provideEventPlugins(),
    provideTaiga(),
    {
      provide: TUI_LANGUAGE,
      useFactory: () =>
        signal(inject(LOCALE_ID).startsWith('it') ? TUI_ITALIAN_LANGUAGE : TUI_ENGLISH_LANGUAGE),
    },
  ],
};
