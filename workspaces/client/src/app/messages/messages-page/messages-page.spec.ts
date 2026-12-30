import { Component } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { By } from '@angular/platform-browser';
import { ActivatedRoute, convertToParamMap, Params, provideRouter } from '@angular/router';
import { provideTaiga, TuiRoot } from '@taiga-ui/core';
import {
  Account,
  Desktop,
  MessageDetail,
  MessageFilters,
  MessageSummary,
} from '../../core/desktop';
import { MailFilters } from '../../core/mail-filters';
import { choose, menu } from '../../shared/choice-select/choice-select.testing';
import { labelMenus, pickLabel } from '../../shared/label-select/label-select.testing';
import { TrashNotice } from '../trash-notice/trash-notice';
import { MessagesPage } from './messages-page';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};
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
  inbox: true,
  url: 'https://mail.google.com/',
});
const detail = (id: number): MessageDetail => ({
  ...summary(id),
  text: `Text ${id}`,
  html: null,
  recipients: [],
  attachments: [],
  notes: [],
  canChangeMail: true,
  changePending: false,
});

/** The trash notice needs the root of Taiga. */
@Component({
  imports: [MessagesPage, TuiRoot],
  template: '<tui-root><app-messages-page /></tui-root>',
})
class Host {}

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
          available: true,
          accounts: async () => [ada, work],
          labelPalette: async () => [{ background: '#c9daf8', text: '#1c4587' }],
          syncStatus: async () => [],
          findMessages,
          gmailLabels: async () => [{ name: 'Clienti', background: null, text: null, messages: 1 }],
          findThreads: async () => ({ total: 1, threads: [[summary(1), summary(2)]] }),
          tags: async () => [],
          readMessage: async (id: number) => detail(id),
          markConversationRead: async () => false,
          ...desktop,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(Host);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    page.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  const type = (text: string) => {
    const input = page.querySelector<HTMLInputElement>('app-message-search input')!;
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
  await click('app-filter-bar app-choice-group button:nth-of-type(2)');
  choose(menu(fixture, 'Account'), 'work@example.com');
  choose(menu(fixture, 'Period'), 'All time');
  pickLabel(labelMenus(fixture)[0], 'Clienti');
  await fixture.whenStable();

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
  expect(page.querySelector<HTMLInputElement>('app-message-search input')!.value).toBe('from:bob');
  expect(page.querySelector('app-message-view')?.textContent).toContain('Text 7');
});

it('asks to connect again the accounts that can only read the mail', async () => {
  const { page } = await render({ accounts: async () => [ada, { ...work, canChangeMail: false }] });

  expect(page.querySelector('app-reconnect-note strong')?.textContent).toBe('work@example.com');
});

it('marks the conversation read once on opening, and lets the message be unread again', async () => {
  const unread = new Set([0]);
  const markConversationRead = vi.fn(async (id: number) => unread.delete(id));
  const markRead = vi.fn(async (id: number, isUnread: boolean) => {
    if (isUnread) unread.add(id);
    else unread.delete(id);
  });
  const { page, click, fixture } = await render({
    readMessage: async (id: number) => ({ ...detail(id), unread: unread.has(id) }),
    markConversationRead,
    markRead,
  });

  await click('app-message-row button');
  await fixture.whenStable();
  expect(markConversationRead).toHaveBeenCalledExactlyOnceWith(0);
  expect(page.querySelector('app-read-state p')?.textContent).toContain('Read.');

  await click('app-read-state button');
  await fixture.whenStable();
  expect(markRead).toHaveBeenCalledExactlyOnceWith(0, true);
  expect(markConversationRead).toHaveBeenCalledTimes(1);
  expect(page.querySelector('app-read-state p')?.textContent).toContain('Unread.');
});

it('moves the open message to the trash, closes it and takes it back', async () => {
  const trashed = { account: 1, messages: ['r0'] };
  const trash = vi.fn(async () => trashed);
  const untrash = vi.fn(async () => undefined);
  const { page, click, fixture, findMessages } = await render({ trash, untrash });
  await click('app-message-row button');
  const searches = findMessages.mock.calls.length;

  await click('app-message-view .trash');

  expect(trash).toHaveBeenCalledExactlyOnceWith(0, false);
  expect(page.querySelector('app-message-view')).toBeNull();
  expect(findMessages.mock.calls.length).toBeGreaterThan(searches);
  const notice = fixture.debugElement.query(By.directive(TrashNotice));
  expect(notice.componentInstance.trashed()).toEqual({
    conversation: false,
    conversations: 1,
    messages: 1,
  });

  notice.componentInstance.undone.emit();
  await fixture.whenStable();
  expect(untrash).toHaveBeenCalledExactlyOnceWith(trashed);
  expect(notice.componentInstance.trashed()).toBeNull();
});

it('moves a whole conversation from the list to the trash', async () => {
  const trash = vi.fn(async () => ({ account: 1, messages: ['r1', 'r2'] }));
  const { fixture, click } = await render({ trash });
  await click('.views app-choice-group:last-of-type button:last-of-type');

  await click('.thread .actions .trash');

  expect(trash).toHaveBeenCalledExactlyOnceWith(1, true);
  const notice = fixture.debugElement.query(By.directive(TrashNotice));
  expect(notice.componentInstance.trashed()).toEqual({
    conversation: true,
    conversations: 1,
    messages: 2,
  });
});

it('moves the chosen conversations to the trash and takes them all back', async () => {
  const trash = vi.fn(async (id: number) => ({ account: 1, messages: [`r${id}`] }));
  const untrash = vi.fn(async () => undefined);
  const { fixture, click } = await render({
    trash,
    untrash,
    findThreads: async () => ({ total: 2, threads: [[summary(1)], [summary(2), summary(3)]] }),
  });
  await click('.views app-choice-group:last-of-type button:last-of-type');

  await click('.pick-all');
  await click('.trash-chosen');

  expect(trash.mock.calls).toEqual([
    [1, false],
    [2, true],
  ]);
  const notice = fixture.debugElement.query(By.directive(TrashNotice));
  expect(notice.componentInstance.trashed()).toEqual({
    conversation: true,
    conversations: 2,
    messages: 2,
  });
  notice.componentInstance.undone.emit();
  await fixture.whenStable();
  expect(untrash.mock.calls).toEqual([
    [{ account: 1, messages: ['r1'] }],
    [{ account: 1, messages: ['r2'] }],
  ]);
});

it('marks a whole conversation read from the list', async () => {
  const markRead = vi.fn(async () => undefined);
  const { click } = await render({
    markRead,
    findThreads: async () => ({
      total: 1,
      threads: [[{ ...summary(1), unread: true }, summary(2)]],
    }),
  });
  await click('.views app-choice-group:last-of-type button:last-of-type');

  await click('.thread .actions .read');

  expect(markRead.mock.calls).toEqual([
    [1, false],
    [2, false],
  ]);
});

const draftContent = {
  kind: 'reply' as const,
  original: 'r1',
  to: ['bob@example.com'],
  cc: [],
  bcc: [],
  subject: 'Re: Subject 0',
  html: '<p>Grazie</p>',
  signature: false,
  files: [],
  forwarded: [],
  inlineQuote: false,
};

function composeDesktop() {
  const sendDraft = vi.fn(async () => undefined);
  return {
    sendDraft,
    desktop: {
      startDraft: async () => ({ accountId: 1, content: draftContent }),
      drafts: async () => [],
      signature: async () => ({ html: '', onReplies: false }),
      saveDraft: async (_: number | null, accountId: number, content: typeof draftContent) => ({
        id: 4,
        accountId,
        updatedAt: 0,
        content,
      }),
      sendDraft,
    },
  };
}

async function settle(fixture: { whenStable: () => Promise<unknown> }) {
  for (let round = 0; round < 3; round++) {
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve));
  }
}

it('writes a reply under the message and sends it once the time to undo is over', async () => {
  // the notice counts with an interval started with the page
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { sendDraft, desktop } = composeDesktop();
  const { fixture, page, click } = await render(desktop);
  await click('app-message-row button');
  await click('app-message-view .reply');
  await settle(fixture);
  expect(page.querySelector('.reading app-message-view + app-compose-panel')).not.toBeNull();

  page.querySelector<HTMLElement>('app-compose-panel .send')!.click();
  await settle(fixture);
  expect(page.querySelector('app-compose-panel')).toBeNull();
  expect(page.querySelector('app-undo-notice .notice')?.textContent).toContain('leaves in a few');
  expect(sendDraft).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(5000);
  await settle(fixture);
  vi.useRealTimers();

  expect(sendDraft).toHaveBeenCalledExactlyOnceWith(4, expect.stringContaining('<p>Grazie</p>'));
});

it('takes a sent mail back into the composer', async () => {
  const { sendDraft, desktop } = composeDesktop();
  const { fixture, page, click } = await render(desktop);
  await click('.write');
  await settle(fixture);
  expect(page.querySelector('.reading app-compose-panel')).not.toBeNull();

  page.querySelector<HTMLElement>('app-compose-panel .send')!.click();
  await settle(fixture);
  page.querySelector<HTMLElement>('app-undo-notice .undo')!.click();
  await settle(fixture);

  expect(page.querySelector('app-compose-panel')).not.toBeNull();
  expect(sendDraft).not.toHaveBeenCalled();
});

it('keeps a reply at the bottom of the pane, and reopens it when the mail does not leave', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { sendDraft, desktop } = composeDesktop();
  sendDraft.mockRejectedValueOnce({ code: 'invalid-address', detail: 'bob' });
  const { fixture, page, click } = await render(desktop);
  await click('app-message-row button');
  await click('app-message-view .reply');
  await settle(fixture);
  page.querySelector<HTMLElement>('app-compose-panel .expand')!.click();
  await settle(fixture);
  expect(page.querySelector('app-compose-panel.whole')).not.toBeNull();

  page.querySelector<HTMLElement>('app-compose-panel .send')!.click();
  await settle(fixture);
  await vi.advanceTimersByTimeAsync(5000);
  await settle(fixture);

  expect(sendDraft).toHaveBeenCalledOnce();
  expect(page.querySelector('app-compose-panel app-command-error')).not.toBeNull();
  expect(page.querySelector('app-compose-panel .send')?.textContent).toContain('Try again');
});

afterEach(() => vi.useRealTimers());

it('puts a label on a conversation, takes it back, and makes a new one for it', async () => {
  const markConversations = vi.fn(async (ids: readonly number[]) => [...ids]);
  const createLabel = vi.fn(async () => undefined);
  const { fixture, page, click } = await render({ markConversations, createLabel });
  await click('app-message-row button');
  await click('.add-label');
  const boxes = page.querySelectorAll<HTMLInputElement>('app-label-picker li input');
  boxes[0].dispatchEvent(new Event('change'));
  await fixture.whenStable();
  await vi.waitFor(() =>
    expect(page.querySelector('app-mark-notice')?.textContent).toContain(
      '“Clienti” put on the conversation.',
    ),
  );

  await click('app-mark-notice .undo');
  const search = page.querySelector<HTMLInputElement>('app-label-picker input[name="label"]')!;
  search.value = 'Preventivi';
  search.dispatchEvent(new Event('input'));
  await fixture.whenStable();
  await click('app-label-picker .create');
  await click('app-label-form [type="submit"]');

  expect(markConversations.mock.calls).toEqual([
    [[0], { kind: 'label', name: 'Clienti' }, true],
    [[0], { kind: 'label', name: 'Clienti' }, false],
    [[0], { kind: 'label', name: 'Preventivi' }, true],
  ]);
  expect(createLabel).toHaveBeenCalledWith('Preventivi', null, { kind: 'of', ids: [0] });
});
