import { TestBed } from '@angular/core/testing';
import { Desktop } from './desktop';
import { ThemeSettings } from './theme-settings';

const desktop = { available: true, useWindowTheme: vi.fn(async () => undefined) };

function open(): ThemeSettings {
  TestBed.resetTestingModule();
  TestBed.configureTestingModule({ providers: [{ provide: Desktop, useValue: desktop }] });
  return TestBed.inject(ThemeSettings);
}

beforeEach(() => {
  localStorage.clear();
  desktop.useWindowTheme.mockClear();
});

it('follows the system until a theme is chosen, and remembers the choice', () => {
  expect(open().theme()).toBe('system');

  open().use('dark');

  const reopened = open();
  expect(reopened.theme()).toBe('dark');
  expect(reopened.isDark()).toBe(true);
});

it('goes back to the system and forgets the choice', () => {
  open().use('light');

  const settings = open();
  settings.use('system');

  expect(settings.isDark()).toBe(false);
  expect(open().theme()).toBe('system');
});

it('gives the title bar the chosen theme, and to macOS when it follows the system', () => {
  const settings = open();
  TestBed.tick();
  settings.use('dark');
  TestBed.tick();

  expect(desktop.useWindowTheme.mock.calls).toEqual([[null], ['dark']]);
});
