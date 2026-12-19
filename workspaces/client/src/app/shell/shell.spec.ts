import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { LanguageSettings } from '../core/language';
import { Shell } from './shell';

it('hands the chosen language to the settings', async () => {
  const use = vi.fn();
  TestBed.configureTestingModule({
    providers: [provideRouter([]), { provide: LanguageSettings, useValue: { current: 'en', use } }],
  });
  const fixture = TestBed.createComponent(Shell);
  await fixture.whenStable();

  (fixture.nativeElement as HTMLElement).querySelector<HTMLElement>('button[lang=it]')?.click();

  expect(use).toHaveBeenCalledWith('it');
});
