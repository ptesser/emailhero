import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Desktop } from '../core/desktop';
import { LanguageSettings } from '../core/language';
import { MailFilters } from '../core/mail-filters';
import { ThemeSettings } from '../core/theme-settings';
import { choose, menu } from '../shared/choice-select/choice-select.testing';
import { Shell } from './shell';

beforeEach(() => localStorage.clear());

const palette = ['#f6c5be', '#ffe6c7', '#fce8b3', '#b9e4d0', '#c9daf8'].map((background) => ({
  background,
  text: '#000000',
}));

async function render(available: boolean) {
  const use = vi.fn();
  const labels = {
    createLabel: vi.fn(async () => undefined),
    editLabel: vi.fn(async () => undefined),
    deleteLabel: vi.fn(async () => undefined),
  };
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([{ path: '**', children: [] }]),
      {
        provide: Desktop,
        useValue: {
          available,
          syncStatus: async () => [],
          useWindowTheme: async () => undefined,
          gmailLabels: async () => [
            { name: 'Clienti', background: '#16a765', text: '#ffffff', messages: 2 },
            { name: 'Clienti/Rossi', background: null, text: null, messages: 1 },
          ],
          labelPalette: async () => palette,
          accounts: async () => [
            { id: 4, email: 'a@example.com', connected: true, canChangeMail: true },
          ],
          ...labels,
        },
      },
      { provide: LanguageSettings, useValue: { current: 'en', use } },
    ],
  });
  const fixture = TestBed.createComponent(Shell);
  await fixture.whenStable();
  return { fixture, shell: fixture.nativeElement as HTMLElement, use, labels };
}

it('starts with the dashboard and keeps the names of the sections when it is closed', async () => {
  const { fixture, shell } = await render(true);
  const names = () => [...shell.querySelectorAll('nav a')].map((a) => a.getAttribute('aria-label'));
  expect(names()).toEqual([
    'Dashboard',
    'Messages',
    'Topics',
    'Tags',
    'Accounts',
    'Data',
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
  const { fixture, use } = await render(true);

  choose(menu(fixture, 'Language'), 'Italiano');

  expect(use).toHaveBeenCalledWith('it');
});

it('hands the chosen theme to the settings', async () => {
  const { fixture, shell } = await render(true);

  shell.querySelector<HTMLElement>('[aria-label="Theme"] button:last-child')!.click();
  await fixture.whenStable();

  expect(TestBed.inject(ThemeSettings).theme()).toBe('dark');
});

it('shows the pages in the desktop app and asks for it in a plain browser', async () => {
  expect((await render(true)).shell.querySelector('router-outlet')).not.toBeNull();

  TestBed.resetTestingModule();
  const { shell } = await render(false);
  expect(shell.querySelector('router-outlet')).toBeNull();
  expect(shell.textContent).toContain('Open the desktop app');
});

it('filters the mail by a Gmail label picked in the sidebar', async () => {
  const { fixture, shell } = await render(true);
  const label = () => shell.querySelector<HTMLButtonElement>('app-label-nav .label')!;

  label().click();
  await fixture.whenStable();

  expect(TestBed.inject(MailFilters).label()).toBe('Clienti');
  expect(TestBed.inject(Router).url).toBe('/messages');
  expect(label().getAttribute('aria-pressed')).toBe('true');

  label().click();
  await fixture.whenStable();
  expect(TestBed.inject(MailFilters).label()).toBeNull();
});

it('stays on the dashboard when a label is picked there, as its figures follow the filters', async () => {
  const { fixture, shell } = await render(true);
  await TestBed.inject(Router).navigateByUrl('/dashboard');

  shell.querySelector<HTMLButtonElement>('app-label-nav .label')!.click();
  await fixture.whenStable();

  expect(TestBed.inject(Router).url).toBe('/dashboard');
});

it('remembers the width given to the sidebar, within its bounds', async () => {
  const { fixture, shell } = await render(true);
  const aside = shell.querySelector('aside')!;
  const resizer = shell.querySelector<HTMLElement>('[role=separator]')!;
  expect(aside.style.width).toBe('224px');

  resizer.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' }));
  await fixture.whenStable();
  expect(aside.style.width).toBe('240px');
  expect(localStorage.getItem('sidebarWidth')).toBe('240');

  resizer.dispatchEvent(new KeyboardEvent('keydown', { key: 'End' }));
  await fixture.whenStable();
  expect(resizer.getAttribute('aria-valuenow')).toBe('448');

  resizer.dispatchEvent(new MouseEvent('dblclick'));
  await fixture.whenStable();
  expect(aside.style.width).toBe('224px');

  shell.querySelector<HTMLElement>('.toggle')!.click();
  await fixture.whenStable();
  expect(aside.style.width).toBe('');
});

async function typeName(
  fixture: { whenStable(): Promise<unknown> },
  shell: HTMLElement,
  name: string,
) {
  const input = shell.querySelector<HTMLInputElement>('.label-task input[name=name]')!;
  input.value = name;
  input.dispatchEvent(new Event('input'));
  await fixture.whenStable();
}

it('makes a new Gmail label in the accounts that can change their mail', async () => {
  const { fixture, shell, labels } = await render(true);

  shell.querySelector<HTMLButtonElement>('.new-label')!.click();
  await fixture.whenStable();
  await typeName(fixture, shell, 'Fatture');
  shell.querySelector<HTMLFormElement>('.label-task form')!.requestSubmit();
  await fixture.whenStable();

  expect(labels.createLabel).toHaveBeenCalledWith('Fatture', palette[4], {
    kind: 'listed',
    ids: [4],
  });
  expect(shell.querySelector('.label-task')).toBeNull();
});

it('renames the label the mail is filtered by, and keeps the filter on it', async () => {
  const { fixture, shell, labels } = await render(true);
  TestBed.inject(MailFilters).label.set('Clienti');

  shell.querySelector<HTMLButtonElement>('app-label-nav .more')!.click();
  await fixture.whenStable();
  shell.querySelector<HTMLButtonElement>('app-label-nav .menu button')!.click();
  await fixture.whenStable();
  await typeName(fixture, shell, 'Clientela');
  shell.querySelector<HTMLFormElement>('.label-task form')!.requestSubmit();
  await fixture.whenStable();

  expect(labels.editLabel).toHaveBeenCalledWith('Clienti', 'Clientela', null);
  expect(TestBed.inject(MailFilters).label()).toBe('Clientela');
});

it('deletes a label only once asked, telling which labels go to the first level', async () => {
  const { fixture, shell, labels } = await render(true);

  shell.querySelector<HTMLButtonElement>('app-label-nav .more')!.click();
  await fixture.whenStable();
  shell.querySelector<HTMLButtonElement>('app-label-nav .menu .delete')!.click();
  await fixture.whenStable();

  expect(labels.deleteLabel).not.toHaveBeenCalled();
  expect(shell.querySelector('app-label-delete')?.textContent).toContain('first level: Rossi');

  shell.querySelector<HTMLButtonElement>('app-label-delete .confirm')!.click();
  await fixture.whenStable();
  expect(labels.deleteLabel).toHaveBeenCalledWith('Clienti');
  expect(shell.querySelector('app-label-delete')).toBeNull();
});

it('tells why a label could not be saved and keeps the form open', async () => {
  const { fixture, shell, labels } = await render(true);
  labels.createLabel.mockRejectedValueOnce({ code: 'label-exists', detail: '' });

  shell.querySelector<HTMLButtonElement>('.new-label')!.click();
  await fixture.whenStable();
  await typeName(fixture, shell, 'Fatture');
  shell.querySelector<HTMLFormElement>('.label-task form')!.requestSubmit();
  await fixture.whenStable();

  expect(shell.querySelector('.label-task app-command-error')).not.toBeNull();
  expect(shell.querySelector('.label-task form')).not.toBeNull();
});

it('hides a label from the sidebar until the hidden ones are shown again', async () => {
  const { fixture, shell } = await render(true);
  const names = () =>
    [...shell.querySelectorAll('app-label-nav .label .name')].map((name) => name.textContent);

  shell.querySelector<HTMLButtonElement>('app-label-nav .more')!.click();
  await fixture.whenStable();
  shell.querySelectorAll<HTMLButtonElement>('app-label-nav .menu button')[2].click();
  await fixture.whenStable();
  expect(names()).toEqual([]);

  shell.querySelector<HTMLButtonElement>('app-label-nav .show-hidden')!.click();
  await fixture.whenStable();
  expect(names()).toEqual(['Clienti', 'Rossi']);
});
