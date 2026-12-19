import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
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
});
const detail = (id: number): MessageDetail => ({
  ...summary(id),
  text: `Text ${id}`,
  html: null,
  recipients: [],
  labels: [],
  attachments: [],
  url: 'https://mail.google.com/',
});

async function render(desktop: Partial<Desktop> = {}) {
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
        provide: Desktop,
        useValue: {
          accounts: async () => [ada, work],
          syncStatus: async () => [],
          findMessages,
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
  expect(page.querySelectorAll('.message')).toHaveLength(50);

  await click('.message');

  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 0');
});

it('searches once the user stops typing, from the first page again', async () => {
  const { page, click, type, findMessages } = await render();
  await click('.more');
  expect(page.querySelectorAll('.message')).toHaveLength(60);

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

  await click('.message');

  expect(page.textContent).toContain('no longer here');
});
