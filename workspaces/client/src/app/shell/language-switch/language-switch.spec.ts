import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { choose, menu, shown } from '../../shared/choice-select/choice-select.testing';
import { LanguageSwitch } from './language-switch';

it('shows the language in use and asks for another one', async () => {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(LanguageSwitch);
  fixture.componentRef.setInput('current', 'en');
  const chosen = vi.fn();
  fixture.componentInstance.languageChange.subscribe(chosen);
  await fixture.whenStable();
  const languages = menu(fixture, 'Language');
  expect(shown(languages)).toBe('English');

  choose(languages, 'Italiano');

  expect(chosen).toHaveBeenCalledExactlyOnceWith('it');
});
