import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { MessageTags } from './message-tags';

const tag = (id: number, name: string) => ({ id, name, color: 0, messages: 0, accounts: [] });

async function render() {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(MessageTags);
  fixture.componentRef.setInput('tags', [tag(1, 'Urgent')]);
  fixture.componentRef.setInput('allTags', [tag(1, 'Urgent'), tag(2, 'To pay'), tag(3, 'Trips')]);
  const added = vi.fn();
  const removed = vi.fn();
  fixture.componentInstance.added.subscribe(added);
  fixture.componentInstance.removed.subscribe(removed);
  await fixture.whenStable();
  const view = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    view.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  const type = async (text: string) => {
    const input = view.querySelector('input')!;
    input.value = text;
    input.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  };
  return { view, click, type, added, removed };
}

it('offers the tags that the message does not have', async () => {
  const { view, click, type, added } = await render();
  await click('.add');
  const choices = () => [...view.querySelectorAll('.choice')].map((c) => c.textContent.trim());
  expect(choices()).toEqual(['To pay', 'Trips']);

  await type('pay');
  expect(choices()).toEqual(['To pay']);
  await click('.choice');

  expect(added).toHaveBeenCalledWith('To pay');
  expect(view.querySelector('.menu')).toBeNull();
});

it('creates a tag only when no one has the name', async () => {
  const { view, click, type, added } = await render();
  await click('.add');
  await type('URGENT');
  expect(view.querySelector('[type=submit]')).toBeNull();

  await type(' New one ');
  await click('[type=submit]');

  expect(added).toHaveBeenCalledWith('New one');
});

it('removes a tag', async () => {
  const { click, removed } = await render();

  await click('.remove');

  expect(removed).toHaveBeenCalledWith(1);
});
