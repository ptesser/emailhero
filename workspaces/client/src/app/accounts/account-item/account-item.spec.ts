import { TestBed } from '@angular/core/testing';
import { AccountItem } from './account-item';

async function render(connected: boolean) {
  const fixture = TestBed.createComponent(AccountItem);
  fixture.componentRef.setInput('account', {
    id: 1,
    provider: 'gmail',
    email: 'ada@example.com',
    connected,
  });
  const removed: { erase: boolean }[] = [];
  fixture.componentInstance.removed.subscribe((choice) => removed.push(choice));
  await fixture.whenStable();
  const item = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    item.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  return { item, removed, click };
}

it.each([
  ['.keep', false],
  ['.erase', true],
])('asks before it removes an account, then emits the choice %s', async (choice, erase) => {
  const { removed, click } = await render(true);

  await click('.remove');
  expect(removed).toEqual([]);
  await click(choice);

  expect(removed).toEqual([{ erase }]);
});

it('only offers to delete what a removed account left', async () => {
  const { item, click } = await render(false);

  await click('.remove');

  expect(item.querySelector('.keep')).toBeNull();
  expect(item.querySelector('.erase')).not.toBeNull();
});
