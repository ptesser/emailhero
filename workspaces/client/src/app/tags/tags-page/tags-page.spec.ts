import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Desktop, Tag } from '../../core/desktop';
import { TagsPage } from './tags-page';

async function render(desktop: Partial<Desktop>) {
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      {
        provide: Desktop,
        useValue: { tags: async () => [], accounts: async () => [], ...desktop },
      },
    ],
  });
  const fixture = TestBed.createComponent(TagsPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const create = async (name: string) => {
    page.querySelector<HTMLElement>('.create')!.click();
    await fixture.whenStable();
    const input = page.querySelector('input')!;
    input.value = name;
    input.dispatchEvent(new Event('input'));
    await fixture.whenStable();
    page.querySelector<HTMLElement>('[type=submit]')!.click();
    await fixture.whenStable();
  };
  return { fixture, page, create };
}

it('creates a tag and lists it', async () => {
  const tags: Tag[] = [];
  const createTag = async (name: string) => {
    tags.push({ id: 1, name, color: 0, messages: 0, accounts: [] });
  };
  const { page, create } = await render({ createTag, tags: async () => [...tags] });
  expect(page.textContent).toContain('No tag yet');

  await create('Urgent');

  expect(page.querySelector('app-tag-item')?.textContent).toContain('Urgent');
});

it('explains that a name is taken', async () => {
  const { page, create } = await render({
    createTag: () => Promise.reject({ code: 'tag-exists' }),
  });

  await create('Urgent');

  expect(page.querySelector('[role=alert]')?.textContent).toContain('Another tag has this name');
});

it('makes a tag a Gmail label in the accounts that can change their mail', async () => {
  const tagToLabel = vi.fn(async () => undefined);
  const { fixture, page } = await render({
    tags: async () => [{ id: 7, name: 'Urgent', color: 0, messages: 2, accounts: [] }],
    accounts: async () => [
      { id: 1, provider: 'google', email: 'a@example.com', connected: true, canChangeMail: true },
    ],
    tagToLabel,
  });

  page.querySelector<HTMLElement>('.convert')!.click();
  await fixture.whenStable();
  page.querySelector<HTMLElement>('.confirm-convert')!.click();
  await fixture.whenStable();

  expect(tagToLabel).toHaveBeenCalledWith(7, true);
});
