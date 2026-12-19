import { TestBed } from '@angular/core/testing';
import { ViewSettings } from './view-settings';

beforeEach(() => localStorage.clear());

it('starts with the panes and remembers the choice', () => {
  const settings = TestBed.inject(ViewSettings);
  expect([settings.layout(), settings.grouping()]).toEqual(['panes', 'messages']);

  settings.useLayout('rows');
  settings.useGrouping('threads');

  TestBed.resetTestingModule();
  const reopened = TestBed.inject(ViewSettings);
  expect([reopened.layout(), reopened.grouping()]).toEqual(['rows', 'threads']);
});

it('ignores a stored value it does not know', () => {
  localStorage.setItem('layout', 'cards');

  expect(TestBed.inject(ViewSettings).layout()).toBe('panes');
});
