import { TestBed } from '@angular/core/testing';
import { ActivatedRoute, convertToParamMap, Params, provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Account, Desktop, MessageDetail, MessageSummary } from '../../core/desktop';
import { MessagesPage } from './messages-page';

const ada: Account = { id: 1, provider: 'gmail', email: 'ada@example.com', connected: true };
const work: Account = { ...ada, id: 2, email: 'work@example.com' };

const summary = (id: number): MessageSummary => ({
  id,
  account: ada.email,
  senderName: 'Bob',
  senderAddress: 'bob@example.com',
  subject: `Subject ${id}`,
  snippet: '',
  sentAt: 0,
  unread: false,
  hasAttachments: false,
  hasNotes: false,
  tags: [],
});
const detail = (id: number): MessageDetail => ({
  ...summary(id),
  text: `Text ${id}`,
  html: null,
  recipients: [],
  labels: [],
  attachments: [],
  notes: [],
  url: 'https://mail.google.com/',
});

beforeEach(() => localStorage.clear());

async function render(desktop: Partial<Desktop> = {}, queryParams: Params = {}) {
  const findMessages = vi.fn(async (query: string, _: number | null, limit: number) =>
    query === 'nothing'
      ? { total: 0, messages: [] }
      : { total: 60, messages: Array.from({ length: Math.min(limit, 60) }, (_, i) => summary(i)) },
  );
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([]),
      {
        provide: ActivatedRoute,
        useValue: { snapshot: { queryParamMap: convertToParamMap(queryParams) } },
      },
      {
        provide: Desktop,
        useValue: {
          accounts: async () => [ada, work],
          syncStatus: async () => [],
          findMessages,
          findThreads: async () => ({ total: 1, threads: [[summary(1), summary(2)]] }),
          tags: async () => [],
          readMessage: async (id: number) => detail(id),
          ...desktop,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(MessagesPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    page.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  const type = (text: string) => {
    const input = page.querySelector('input')!;
    input.value = text;
    input.dispatchEvent(new Event('input'));
  };
  return { fixture, page, click, type, findMessages };
}

it('lists all the mail and opens a message', async () => {
  const { page, click } = await render();
  expect(page.querySelector('[role=status]')?.textContent).toContain('60 messages');
  expect(page.querySelectorAll('app-message-row button')).toHaveLength(50);

  await click('app-message-row button');

  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 0');
});

it('searches once the user stops typing, from the first page again', async () => {
  const { page, click, type, findMessages } = await render();
  await click('.more');
  expect(page.querySelectorAll('app-message-row button')).toHaveLength(60);

  type('noth');
  type('nothing');

  await vi.waitFor(() => expect(page.textContent).toContain('No message matches'));
  const queries = findMessages.mock.calls.map(([query]) => query);
  expect(queries).not.toContain('noth');
  expect(findMessages).toHaveBeenLastCalledWith('nothing', null, 50);
});

it('narrows the list to one account', async () => {
  const { click, findMessages } = await render();

  await click('app-account-filter button:last-of-type');

  expect(findMessages).toHaveBeenLastCalledWith('', 2, 50);
});

it('sends to the accounts when none is connected', async () => {
  const { page } = await render({ accounts: async () => [{ ...ada, connected: false }] });

  expect(page.querySelector('a')?.getAttribute('href')).toBe('/accounts');
  expect(page.querySelector('app-message-search')).toBeNull();
});

it('explains why the messages cannot be shown', async () => {
  const { page } = await render({ findMessages: () => Promise.reject({ code: 'storage' }) });

  expect(page.querySelector('[role=alert]')?.textContent).toContain('local data');
});

it('tells when a message is gone meanwhile', async () => {
  const { page, click } = await render({ readMessage: async () => null });

  await click('app-message-row button');

  expect(page.textContent).toContain('no longer here');
});

it('shows the conversations with their replies', async () => {
  const { page, click } = await render();

  await click('app-choice-group:last-of-type button:last-of-type');
  expect(page.querySelector('[role=status]')?.textContent).toContain('1 conversation');
  await click('app-message-row button');

  expect(page.querySelectorAll('.nested app-message-row')).toHaveLength(2);
  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 2');
});

it('gives the whole window to the list and then to the message', async () => {
  const { page, click } = await render();
  const hidden = () =>
    ['.results', '.reading'].map((part) => page.querySelector<HTMLElement>(part)!.hidden);

  await click('app-choice-group button:last-of-type');
  expect(hidden()).toEqual([false, true]);
  await click('app-message-row button');
  expect(hidden()).toEqual([true, false]);
  await click('.back');
  expect(hidden()).toEqual([false, true]);
});

it('saves a note and shows it', async () => {
  const notes: MessageDetail['notes'] = [];
  const addNote = vi.fn(async (_: number, body: string) => {
    notes.push({ id: 1, body, createdAt: 0 });
  });
  const { fixture, page, click } = await render({
    addNote,
    readMessage: async (id) => ({ ...detail(id), notes: [...notes] }),
  });
  await click('app-message-row button');
  const textarea = page.querySelector('textarea')!;
  textarea.value = 'Call back';
  textarea.dispatchEvent(new Event('input'));
  await fixture.whenStable();

  await click('app-message-notes [type=submit]');
  await fixture.whenStable();

  expect(addNote).toHaveBeenCalledWith(0, 'Call back');
  expect(page.querySelector('app-message-notes article')?.textContent).toContain('Call back');
});

it('explains why a tag was not removed', async () => {
  const tags = [{ id: 1, name: 'Urgent', color: 0 }];
  const { page, click } = await render({
    readMessage: async (id) => ({ ...detail(id), tags }),
    untagMessage: () => Promise.reject({ code: 'storage' }),
  });
  await click('app-message-row button');

  await click('app-message-tags .remove');

  expect(page.querySelector('[role=alert]')?.textContent).toContain('local data');
});

it('opens on the search and on the message a link asks for', async () => {
  const { page, findMessages } = await render(
    {},
    { query: 'from:bob', account: '2', message: '7' },
  );

  expect(findMessages).toHaveBeenLastCalledWith('from:bob', 2, 50);
  expect(page.querySelector('input')!.value).toBe('from:bob');
  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 7');
});
