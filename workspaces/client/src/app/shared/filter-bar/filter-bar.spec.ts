import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Account, LabelCount, MessageFilters } from '../../core/desktop';
import { choose, menu, menuLabels } from '../choice-select/choice-select.testing';
import { labelMenus, pickLabel } from '../label-select/label-select.testing';
import { FilterBar } from './filter-bar';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};
const work: Account = { ...ada, id: 2, email: 'work@example.com' };
const clienti: LabelCount = { name: 'Clienti', background: null, text: null, messages: 3 };
const chosen: MessageFilters = { accountId: null, place: 'inbox', label: null, months: 12 };

function render(
  inputs: Partial<{
    filters: MessageFilters;
    accounts: Account[];
    labels: LabelCount[];
    changed: boolean;
  }> = {},
) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(FilterBar);
  fixture.componentRef.setInput('filters', inputs.filters ?? chosen);
  fixture.componentRef.setInput('accounts', inputs.accounts ?? [ada, work]);
  fixture.componentRef.setInput('labels', inputs.labels ?? [clienti]);
  fixture.componentRef.setInput('changed', inputs.changed ?? false);
  fixture.detectChanges();
  return { fixture, bar: fixture.nativeElement as HTMLElement };
}

it('tells each choice the user makes', () => {
  const { fixture, bar } = render();
  const events: unknown[] = [];
  const bar$ = fixture.componentInstance;
  bar$.placeChange.subscribe((place) => events.push(['place', place]));
  bar$.accountChange.subscribe((account) => events.push(['account', account]));
  bar$.monthsChange.subscribe((months) => events.push(['months', months]));
  bar$.labelChange.subscribe((label) => events.push(['label', label]));

  const places = [...bar.querySelectorAll('app-choice-group button')] as HTMLButtonElement[];
  expect(places.map((button) => button.getAttribute('aria-pressed'))).toEqual([
    'true',
    'false',
    'false',
  ]);
  places[1].click();
  choose(menu(fixture, 'Account'), 'work@example.com');
  choose(menu(fixture, 'Period'), 'All time');
  pickLabel(labelMenus(fixture)[0], 'Clienti');

  expect(events).toEqual([
    ['place', 'archived'],
    ['account', 2],
    ['months', null],
    ['label', 'Clienti'],
  ]);
});

it('leaves out the account with one only, and offers to clear only what was changed', () => {
  const { fixture, bar } = render({ accounts: [ada] });
  expect(menuLabels(fixture)).toEqual(['Period']);
  expect(bar.querySelector('.reset')).toBeNull();

  TestBed.resetTestingModule();
  const changed = render({ changed: true }).bar;
  expect(changed.querySelector('.reset')).not.toBeNull();
});

it('shows the label menu only when there are labels or one is chosen', () => {
  expect(labelMenus(render({ labels: [] }).fixture)).toHaveLength(0);

  TestBed.resetTestingModule();
  const { fixture } = render({ filters: { ...chosen, label: 'Old' }, labels: [] });
  expect(labelMenus(fixture)).toHaveLength(1);
});
