import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Desktop } from '../core/desktop';
import { LanguageSettings } from '../core/language';
import { Shell } from './shell';

async function render(available: boolean) {
  const use = vi.fn();
  TestBed.configureTestingModule({
    providers: [
      provideRouter([]),
      { provide: Desktop, useValue: { available } },
      { provide: LanguageSettings, useValue: { current: 'en', use } },
    ],
  });
  const fixture = TestBed.createComponent(Shell);
  await fixture.whenStable();
  return { shell: fixture.nativeElement as HTMLElement, use };
}

it('hands the chosen language to the settings', async () => {
  const { shell, use } = await render(true);

  shell.querySelector<HTMLElement>('button[lang=it]')?.click();

  expect(use).toHaveBeenCalledWith('it');
});

it('shows the pages in the desktop app and asks for it in a plain browser', async () => {
  expect((await render(true)).shell.querySelector('router-outlet')).not.toBeNull();

  TestBed.resetTestingModule();
  const { shell } = await render(false);
  expect(shell.querySelector('router-outlet')).toBeNull();
  expect(shell.textContent).toContain('Open the desktop app');
});
