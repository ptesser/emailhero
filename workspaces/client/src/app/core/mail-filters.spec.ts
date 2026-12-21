import { TestBed } from '@angular/core/testing';
import { Account } from './desktop';
import { MailFilters } from './mail-filters';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};

beforeEach(() => localStorage.clear());

it('starts on the inbox of the last 12 months, and remembers what is chosen', () => {
  const filters = TestBed.inject(MailFilters);
  expect(filters.chosen()).toEqual({ accountId: null, place: 'inbox', label: null, months: 12 });
  expect(filters.changed()).toBe(false);

  filters.months.set(null);
  filters.accountId.set(1);
  TestBed.tick();

  TestBed.resetTestingModule();
  const again = TestBed.inject(MailFilters);
  expect(again.chosen()).toEqual({ accountId: 1, place: 'inbox', label: null, months: null });
  expect(again.changed()).toBe(true);
  again.reset();
  expect(again.changed()).toBe(false);
});

it('looks at all the mail when a label is picked, and lets it go at the second pick', () => {
  const filters = TestBed.inject(MailFilters);

  filters.toggleLabel('Clienti');
  expect([filters.label(), filters.place()]).toEqual(['Clienti', 'all']);

  filters.toggleLabel('Clienti');
  expect(filters.label()).toBeNull();
});

it('counts an account that is gone as all of them', () => {
  const filters = TestBed.inject(MailFilters);
  filters.accountId.set(2);

  expect(filters.among([ada]).accountId).toBeNull();
  filters.accountId.set(1);
  expect(filters.among([ada]).accountId).toBe(1);
});

it('starts again from the defaults when what was stored cannot be read', () => {
  localStorage.setItem('filters', '{broken');

  expect(TestBed.inject(MailFilters).place()).toBe('inbox');
});
