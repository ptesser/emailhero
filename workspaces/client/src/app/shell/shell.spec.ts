import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Desktop } from '../core/desktop';
import { LanguageSettings } from '../core/language';
import { Shell } from './shell';

beforeEach(() => localStorage.clear());

async function render(available: boolean) {
  const use = vi.fn();
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([]),
      { provide: Desktop, useValue: { available, syncStatus: async () => [] } },
      { provide: LanguageSettings, useValue: { current: 'en', use } },
    ],
  });
  const fixture = TestBed.createComponent(Shell);
  await fixture.whenStable();
  return { fixture, shell: fixture.nativeElement as HTMLElement, use };
}

it('starts with the dashboard and keeps the names of the sections when it is closed', async () => {
  const { fixture, shell } = await render(true);
  const names = () => [...shell.querySelectorAll('nav a')].map((a) => a.getAttribute('aria-label'));
  expect(names()).toEqual([
    'Dashboard',
    'Messages',
    'Tags',
    'Search by meaning',
    'Accounts',
    'Status',
  ]);
  expect(shell.querySelector('nav')?.textContent).toContain('Dashboard');

  shell.querySelector<HTMLElement>('.toggle')!.click();
  await fixture.whenStable();

  expect(shell.querySelector('nav')?.textContent).not.toContain('Dashboard');
  expect(names()).toContain('Dashboard');
  expect(shell.querySelector('app-language-switch')).toBeNull();
});

it('hands the chosen language to the settings', async () => {
  const { shell, use } = await render(true);

  const select = shell.querySelector('select')!;
  select.value = 'it';
  select.dispatchEvent(new Event('change'));

  expect(use).toHaveBeenCalledWith('it');
});

it('shows the pages in the desktop app and asks for it in a plain browser', async () => {
  expect((await render(true)).shell.querySelector('router-outlet')).not.toBeNull();

  TestBed.resetTestingModule();
  const { shell } = await render(false);
  expect(shell.querySelector('router-outlet')).toBeNull();
  expect(shell.textContent).toContain('Open the desktop app');
});
