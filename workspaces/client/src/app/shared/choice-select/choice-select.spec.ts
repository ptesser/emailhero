import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { ChoiceSelect } from './choice-select';
import { choose, menu, shown } from './choice-select.testing';

it('shows the choice in use and hands over the value of another one', async () => {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(ChoiceSelect<number | null>);
  fixture.componentRef.setInput('label', 'Account');
  fixture.componentRef.setInput('choices', [
    { value: null, name: 'All' },
    { value: 7, name: 'Ada' },
  ]);
  fixture.componentRef.setInput('selected', 7);
  const chosen = vi.fn();
  fixture.componentInstance.chosen.subscribe(chosen);
  await fixture.whenStable();
  const accounts = menu(fixture, 'Account');
  expect(accounts.nativeElement.querySelector('label').textContent.trim()).toBe('Account');
  expect(shown(accounts)).toBe('Ada');

  choose(accounts, 'All');
  fixture.componentRef.setInput('selected', null);
  await fixture.whenStable();
  expect(shown(accounts)).toBe('All');
  choose(accounts, 'Ada');

  expect(chosen.mock.calls).toEqual([[null], [7]]);
});
