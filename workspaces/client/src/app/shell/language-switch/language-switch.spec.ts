import { TestBed } from '@angular/core/testing';
import { LanguageSwitch } from './language-switch';

it('shows the language in use and asks for another one', async () => {
  const fixture = TestBed.createComponent(LanguageSwitch);
  fixture.componentRef.setInput('current', 'en');
  const chosen = vi.fn();
  fixture.componentInstance.languageChange.subscribe(chosen);
  await fixture.whenStable();
  const select = (fixture.nativeElement as HTMLElement).querySelector('select')!;
  expect(select.value).toBe('en');

  select.value = 'it';
  select.dispatchEvent(new Event('change'));

  expect(chosen).toHaveBeenCalledExactlyOnceWith('it');
});
