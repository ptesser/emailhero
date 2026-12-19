import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { App } from './app';

it('shows the pages inside the Taiga root', async () => {
  // the test browser has no media queries, which the Taiga root reads
  window.matchMedia ??= () =>
    ({
      matches: false,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
    }) as never;
  TestBed.configureTestingModule({ providers: [provideTaiga(), provideRouter([])] });
  const fixture = TestBed.createComponent(App);
  await fixture.whenStable();

  expect(
    (fixture.nativeElement as HTMLElement).querySelector('tui-root router-outlet'),
  ).not.toBeNull();
});
