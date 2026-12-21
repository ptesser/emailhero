import { TestBed } from '@angular/core/testing';
import { ActivatedRoute, convertToParamMap, Params, provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import {
  Account,
  Desktop,
  MessageDetail,
  MessageFilters,
  MessageSummary,
  SemanticStatus,
  Topic,
} from '../../core/desktop';
import { MailFilters } from '../../core/mail-filters';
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
  labels: [],
  starred: false,
  important: false,
});
const detail = (id: number): MessageDetail => ({
  ...summary(id),
  text: `Text ${id}`,
  html: null,
  recipients: [],
  attachments: [],
  notes: [],
  url: 'https://mail.google.com/',
});

const inbox = { accountId: null, place: 'inbox', label: null, months: 12 };

beforeEach(() => localStorage.clear());

async function render(desktop: Partial<Desktop> = {}, queryParams: Params = {}) {
  const findMessages = vi.fn(async (query: string, _: MessageFilters, limit: number) =>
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
          gmailLabels: async () => [{ name: 'Clienti', background: null, text: null, messages: 1 }],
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
  expect(findMessages).toHaveBeenLastCalledWith('nothing', inbox, 50);
});

it('narrows the list with the shared filters, and clears them', async () => {
  const { fixture, page, click, findMessages } = await render();
  const choose = async (index: number, value: string) => {
    const select = page.querySelectorAll<HTMLSelectElement>('app-filter-bar select')[index];
    select.value = value;
    select.dispatchEvent(new Event('change'));
    await fixture.whenStable();
  };

  await click('app-filter-bar app-choice-group button:nth-of-type(2)');
  await choose(0, '2');
  await choose(1, '');
  await choose(2, 'Clienti');

  const chosen = { accountId: 2, place: 'archived', label: 'Clienti', months: null };
  expect(findMessages).toHaveBeenLastCalledWith('', chosen, 50);
  expect(TestBed.inject(MailFilters).chosen()).toEqual(chosen);

  await click('app-filter-bar .reset');
  expect(findMessages).toHaveBeenLastCalledWith('', inbox, 50);
  expect(page.querySelector('app-filter-bar .reset')).toBeNull();
});

it('follows a label picked in the sidebar', async () => {
  const { fixture, findMessages } = await render();
  TestBed.inject(MailFilters).toggleLabel('Clienti');
  await fixture.whenStable();

  await vi.waitFor(() =>
    expect(findMessages).toHaveBeenLastCalledWith(
      '',
      { ...inbox, place: 'all', label: 'Clienti' },
      50,
    ),
  );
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

  await click('.views app-choice-group:last-of-type button:last-of-type');
  expect(page.querySelector('[role=status]')?.textContent).toContain('1 conversation');
  await click('app-message-row button');

  expect(page.querySelectorAll('.nested app-message-row')).toHaveLength(2);
  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 2');
});

it('gives the whole window to the list and then to the message', async () => {
  const { page, click } = await render();
  const hidden = () =>
    ['.results', '.reading'].map((part) => page.querySelector<HTMLElement>(part)!.hidden);

  await click('.views app-choice-group button:nth-of-type(2)');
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
  const { page, findMessages } = await render({}, { query: 'from:bob', message: '7' });

  expect(findMessages).toHaveBeenLastCalledWith('from:bob', inbox, 50);
  expect(page.querySelector('input')!.value).toBe('from:bob');
  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 7');
});

describe('as a graph of a topic', () => {
  const ready: SemanticStatus = {
    enabled: true,
    model: 'bge-m3',
    state: 'ready',
    done: 10,
    total: 10,
  };
  const node = (messageId: number) => ({
    messageId,
    subject: `Conversation ${messageId}`,
    people: ['Bob'],
    messages: 2,
    firstAt: 0,
    lastAt: messageId,
    score: 0.8,
    tag: null,
  });
  const topic: Topic = {
    nodes: [node(7), node(8), node(9)],
    edges: [
      { from: 0, to: 1, similarity: 0.9, strong: true, sharedPeople: 1 },
      { from: 0, to: 2, similarity: 0.65, strong: false, sharedPeople: 0 },
    ],
  };

  async function graph(status: SemanticStatus, queryParams: Params = { query: 'invoice' }) {
    localStorage.setItem('layout', 'graph');
    const findTopic = vi.fn(async () => topic);
    const rendered = await render({ semanticStatus: async () => status, findTopic }, queryParams);
    return { ...rendered, findTopic };
  }

  it('sends to the page that turns the search by meaning on', async () => {
    const { page, findTopic, findMessages } = await graph({
      ...ready,
      enabled: false,
      state: 'off',
    });

    expect(page.querySelector('a[href="/semantic"]')?.textContent).toContain('Turn it on');
    expect(findTopic).not.toHaveBeenCalled();
    expect(findMessages).not.toHaveBeenCalled();
  });

  it('asks for a topic first', async () => {
    const { page, findTopic } = await graph(ready, {});

    expect(page.querySelector('.hint')?.textContent).toContain('Write a topic');
    expect(findTopic).not.toHaveBeenCalled();
  });

  it('shows the conversations of the topic, the strong links first, and opens one', async () => {
    const { page, click, findTopic } = await graph({ ...ready, done: 4 });

    expect(findTopic).toHaveBeenCalledWith('invoice', inbox);
    expect(page.querySelector('[role=status]')?.textContent).toContain(
      '3 conversations close to the topic',
    );
    expect(page.querySelector('[role=status]')?.textContent).toContain('read 4 of 10');
    expect(page.querySelectorAll('app-topic-graph line')).toHaveLength(1);
    await click('.views app-choice-group:last-of-type button:last-of-type');
    expect(page.querySelectorAll('app-topic-graph line')).toHaveLength(2);

    await click('app-topic-timeline button');
    expect(page.querySelector('app-topic-links h2')?.textContent).toContain('Conversation 9');
    await click('app-topic-links [tuiButton]');
    expect(page.querySelector<HTMLElement>('.results')!.hidden).toBe(true);
    expect(page.querySelector('app-message-view')?.textContent).toContain('Text 9');
  });

  it('tells when Ollama is not ready', async () => {
    const { page } = await graph({ ...ready, state: 'not-running' });

    expect(page.textContent).toContain('Ollama is not ready on this computer.');
  });
});
