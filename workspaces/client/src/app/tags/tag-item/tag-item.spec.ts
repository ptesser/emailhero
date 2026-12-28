import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Tag } from '../../core/desktop';
import { TagItem } from './tag-item';

const urgent: Tag = { id: 1, name: 'Urgent', color: 0, messages: 3, accounts: ['ada@example.com'] };
const trips: Tag = { ...urgent, id: 2, name: 'Trips' };

async function render(allTags: Tag[], canConvert = false, tag = urgent) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(TagItem);
  fixture.componentRef.setInput('tag', tag);
  fixture.componentRef.setInput('allTags', allTags);
  fixture.componentRef.setInput('canConvert', canConvert);
  await fixture.whenStable();
  const item = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    item.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  return { component: fixture.componentInstance, fixture, item, click };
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

it('makes the tag a Gmail label, removing the tag unless asked to keep it', async () => {
  const { component, fixture, item, click } = await render([urgent], true);
  const converted: boolean[] = [];
  component.converted.subscribe((removeTag) => converted.push(removeTag));

  await click('.convert');
  await click('.confirm-convert');
  await click('.convert');
  item.querySelector<HTMLInputElement>('.remove-tag input')!.dispatchEvent(new Event('change'));
  await fixture.whenStable();
  await click('.confirm-convert');

  expect(converted).toEqual([true, false]);
});

it('offers no Gmail label for a tag on no message, or when no account can change labels', async () => {
  expect((await render([urgent], false)).item.querySelector('.convert')).toBeNull();
  TestBed.resetTestingModule();
  const unused = { ...urgent, messages: 0 };
  expect((await render([unused], true, unused)).item.querySelector('.convert')).toBeNull();
});
