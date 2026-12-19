import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Tag } from '../../core/desktop';
import { TagItem } from './tag-item';

const urgent: Tag = { id: 1, name: 'Urgent', color: 0, messages: 3, accounts: ['ada@example.com'] };
const trips: Tag = { ...urgent, id: 2, name: 'Trips' };

async function render(allTags: Tag[]) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(TagItem);
  fixture.componentRef.setInput('tag', urgent);
  fixture.componentRef.setInput('allTags', allTags);
  await fixture.whenStable();
  const item = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    item.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  return { component: fixture.componentInstance, item, click };
}

it('tells where the tag is used', async () => {
  const { item } = await render([urgent]);

  expect(item.textContent).toContain('3 messages');
  expect(item.textContent).toContain('ada@example.com');
  expect(item.querySelector('.merge')).toBeNull();
});

it('merges into another tag', async () => {
  const { component, item, click } = await render([urgent, trips]);
  const merged = vi.fn();
  component.merged.subscribe(merged);

  await click('.merge');
  expect(item.querySelectorAll('.into')).toHaveLength(1);
  await click('.into');

  expect(merged).toHaveBeenCalledWith({ into: 2 });
});

it('deletes only after a confirmation', async () => {
  const { component, click } = await render([urgent]);
  const deleted = vi.fn();
  component.deleted.subscribe(deleted);

  await click('.delete');
  expect(deleted).not.toHaveBeenCalled();
  await click('.confirm-delete');

  expect(deleted).toHaveBeenCalledOnce();
});
