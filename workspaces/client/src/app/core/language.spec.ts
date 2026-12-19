import { DOCUMENT, LOCALE_ID } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { LanguageSettings, startRedirect } from './language';

const stored = (language: string | null) => ({ getItem: () => language });

describe('startRedirect', () => {
  it.each([
    ['the system language', null, ['it-IT', 'en'], '/it/'],
    ['the first supported system language', null, ['fr', 'it'], '/it/'],
    ['the choice of the user over the system', 'it', ['en'], '/it/'],
    ['English when it was chosen', 'en', ['it-IT'], null],
    ['English when nothing else is supported', null, ['fr'], null],
    ['the system language when the stored one is unknown', 'xx', ['it'], '/it/'],
  ])('opens %s', (_, language, system, expected) => {
    expect(startRedirect('/', stored(language), system, false)).toBe(expected);
  });

  it('stays on a build already opened', () => {
    expect(startRedirect('/it/', stored('it'), [], false)).toBeNull();
  });

  it('stays where it is when only one language is served', () => {
    expect(startRedirect('/', stored('it'), [], true)).toBeNull();
  });
});

describe('LanguageSettings', () => {
  it('remembers the choice and opens its build', () => {
    const setItem = vi.fn();
    const assign = vi.fn();
    TestBed.configureTestingModule({
      providers: [
        { provide: LOCALE_ID, useValue: 'en' },
        {
          provide: DOCUMENT,
          useValue: { defaultView: { localStorage: { setItem }, location: { assign } } },
        },
      ],
    });
    const settings = TestBed.inject(LanguageSettings);

    settings.use('it');

    expect(settings.current).toBe('en');
    expect(setItem).toHaveBeenCalledWith('language', 'it');
    expect(assign).toHaveBeenCalledWith('/it/');
  });
});
