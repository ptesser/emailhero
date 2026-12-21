import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Account, MessageFilters } from '../../core/desktop';
import { FilterBar } from './filter-bar';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};
const work: Account = { ...ada, id: 2, email: 'work@example.com' };
const chosen: MessageFilters = { accountId: null, place: 'inbox', label: null, months: 12 };

function render(
  inputs: Partial<{
    filters: MessageFilters;
    accounts: Account[];
    labels: string[];
    changed: boolean;
  }> = {},
) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(FilterBar);
  fixture.componentRef.setInput('filters', inputs.filters ?? chosen);
  fixture.componentRef.setInput('accounts', inputs.accounts ?? [ada, work]);
  fixture.componentRef.setInput('labels', inputs.labels ?? ['Clienti']);
  fixture.componentRef.setInput('changed', inputs.changed ?? false);
  fixture.detectChanges();
  return { fixture, bar: fixture.nativeElement as HTMLElement };
}

function choose(select: HTMLSelectElement, index: number): void {
  select.selectedIndex = index;
  select.dispatchEvent(new Event('change'));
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
  const [account, period, label] = [...bar.querySelectorAll('select')];
  choose(account, 2);
  choose(period, 4);
  choose(label, 1);

  expect(events).toEqual([
    ['place', 'archived'],
    ['account', 2],
    ['months', null],
    ['label', 'Clienti'],
  ]);
});

it('leaves out the account with one only, and offers to clear only what was changed', () => {
  const { bar } = render({ accounts: [ada] });
  expect(bar.querySelectorAll('select')).toHaveLength(2);
  expect(bar.querySelector('.reset')).toBeNull();

  TestBed.resetTestingModule();
  const changed = render({ changed: true }).bar;
  expect(changed.querySelector('.reset')).not.toBeNull();
});

it('keeps a chosen label that Gmail no longer lists', () => {
  const { bar } = render({ filters: { ...chosen, label: 'Old' }, labels: [] });

  const options = [...bar.querySelectorAll('select:last-of-type option')];
  expect(options.map((option) => option.textContent?.trim())).toContain('Old');
});
