import { TestBed } from '@angular/core/testing';
import { ThemeSwitch } from './theme-switch';

it('shows the theme in use and asks for another one', async () => {
  const fixture = TestBed.createComponent(ThemeSwitch);
  fixture.componentRef.setInput('current', 'system');
  const chosen = vi.fn();
  fixture.componentInstance.themeChange.subscribe(chosen);
  await fixture.whenStable();
  const group = (fixture.nativeElement as HTMLElement).querySelector('[role="group"]');
  const buttons = [...(group?.querySelectorAll('button') ?? [])];

  expect(group?.getAttribute('aria-label')).toBe('Theme');
  expect(buttons.map((button) => button.getAttribute('aria-pressed'))).toEqual([
    'true',
    'false',
    'false',
  ]);
  buttons[2].click();

  expect(chosen).toHaveBeenCalledExactlyOnceWith('dark');
});
