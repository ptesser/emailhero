import { TestBed } from '@angular/core/testing';
import { Language } from '../../core/language';
import { LanguageSwitch } from './language-switch';

async function render() {
  const fixture = TestBed.createComponent(LanguageSwitch);
  fixture.componentRef.setInput('current', 'en');
  const chosen: Language[] = [];
  fixture.componentInstance.languageChange.subscribe((language) => chosen.push(language));
  await fixture.whenStable();
  const buttons = [...(fixture.nativeElement as HTMLElement).querySelectorAll('button')];
  return { buttons, chosen };
}

it('marks the language in use', async () => {
  const { buttons } = await render();

  expect(
    buttons.map((button) => button.ariaPressed ?? button.getAttribute('aria-pressed')),
  ).toEqual(['true', 'false']);
});

it('asks for another language, not for the one in use', async () => {
  const { buttons, chosen } = await render();

  buttons.forEach((button) => button.click());

  expect(chosen).toEqual(['it']);
});
