import { TestBed } from '@angular/core/testing';
import { MessageSummary } from '../../core/desktop';
import { MessageList } from './message-list';

const message: MessageSummary = {
  id: 1,
  account: 'ada@example.com',
  senderName: 'Bob Green',
  senderAddress: 'bob@example.com',
  subject: 'Invoice',
  snippet: 'Here it is',
  sentAt: new Date(2026, 2, 1, 9, 30).getTime(),
  unread: false,
  hasAttachments: false,
  hasNotes: false,
  tags: [],
  labels: [],
  starred: false,
  important: false,
  inbox: true,
  url: 'https://mail.google.com/',
};

async function render(threads: MessageSummary[][], total = threads.length) {
  const fixture = TestBed.createComponent(MessageList);
  fixture.componentRef.setInput('threads', threads);
  fixture.componentRef.setInput('total', total);
  await fixture.whenStable();
  return { fixture, list: fixture.nativeElement as HTMLElement };
}

it('tells who wrote, when and what', async () => {
  const { list } = await render([
    [message],
    [{ ...message, id: 2, senderName: '', subject: '', sentAt: Date.now() }],
  ]);
  const [first, second] = list.querySelectorAll('li');

  expect(first.textContent).toContain('Bob Green');
  expect(first.querySelector('time')?.textContent).toBe('Mar 1, 2026');
  expect(second.textContent).toContain('bob@example.com');
  expect(second.textContent).toContain('(no subject)');
  expect(second.querySelector('time')?.textContent).toMatch(/^\d+:\d\d/);
});

it('marks unread messages, attachments, notes and tags', async () => {
  const tag = { id: 1, name: 'Urgent', color: 1 };
  const { list } = await render([
    [message],
    [{ ...message, id: 2, unread: true, hasAttachments: true, hasNotes: true, tags: [tag] }],
  ]);
  const marks = [...list.querySelectorAll('li')].map((item) =>
    [...item.querySelectorAll('[role=img]')].map((mark) => mark.getAttribute('aria-label')),
  );

  expect(marks).toEqual([[], ['With notes', 'With attachments', 'Unread']]);
  expect(list.querySelectorAll('li')[1].textContent).toContain('Urgent');
});

it('shows every reply of a conversation under it', async () => {
  const reply = { ...message, id: 2, senderName: 'Ada', subject: 'Re: Invoice', snippet: 'Thanks' };
  const { fixture, list } = await render([[message, reply]]);
  const opened = vi.fn();
  fixture.componentInstance.opened.subscribe(opened);
  expect(list.textContent).toContain('Bob Green, Ada');
  expect(list.querySelector('.nested')).toBeNull();

  list.querySelector<HTMLElement>('.replies')!.click();
  await fixture.whenStable();

  const replies = list.querySelectorAll<HTMLElement>('.nested app-message-row button');
  expect([...replies].map((item) => item.querySelector('.snippet')?.textContent)).toEqual([
    'Here it is',
    'Thanks',
  ]);
  replies[0].click();
  expect(opened).toHaveBeenCalledWith(1);

  list.querySelector<HTMLElement>('.replies')!.click();
  await fixture.whenStable();
  expect(list.querySelector('.nested')).toBeNull();
});

it('opens a message and asks for more only when there are', async () => {
  const { fixture, list } = await render([[message]], 2);
  const opened = vi.fn();
  const moreAsked = vi.fn();
  fixture.componentInstance.opened.subscribe(opened);
  fixture.componentInstance.moreAsked.subscribe(moreAsked);

  list.querySelector<HTMLElement>('app-message-row button')!.click();
  list.querySelector<HTMLElement>('.more')!.click();
  expect(opened).toHaveBeenCalledWith(1);
  expect(moreAsked).toHaveBeenCalledOnce();

  fixture.componentRef.setInput('total', 1);
  await fixture.whenStable();
  expect(list.querySelector('.more')).toBeNull();
});

it('moves a conversation, or one of its messages, to the trash', async () => {
  const reply = { ...message, id: 2 };
  const { fixture, list } = await render([[message, reply], [{ ...message, id: 3 }]]);
  const trashed = vi.fn();
  fixture.componentInstance.trashed.subscribe(trashed);
  const [conversation, single] = list.querySelectorAll<HTMLElement>('.thread .actions .trash');
  expect(conversation.textContent).toContain('Delete the conversation');
  expect(single.textContent).toContain('Delete the message');

  conversation.click();
  single.click();
  list.querySelector<HTMLElement>('.replies')!.click();
  await fixture.whenStable();
  list.querySelectorAll<HTMLElement>('.nested .actions .trash')[1].click();

  expect(trashed.mock.calls.map(([request]) => request)).toEqual([
    { id: 1, conversation: true, messages: [1, 2] },
    { id: 3, conversation: false, messages: [3] },
    { id: 2, conversation: false, messages: [2] },
  ]);
});

it('marks a whole conversation, or one of its messages, read or unread', async () => {
  const reply = { ...message, id: 2, unread: true };
  const { fixture, list } = await render([[message, reply]]);
  const readChanged = vi.fn();
  fixture.componentInstance.readChanged.subscribe(readChanged);

  list.querySelector<HTMLElement>('.thread .actions .read')!.click();
  list.querySelector<HTMLElement>('.replies')!.click();
  await fixture.whenStable();
  list.querySelectorAll<HTMLElement>('.nested .actions .read')[0].click();

  expect(readChanged.mock.calls.map(([request]) => request)).toEqual([
    { messages: [1, 2], unread: false },
    { messages: [1], unread: true },
  ]);
});

it('chooses conversations to archive them or to put labels on them', async () => {
  const label = { name: 'Clients', background: null, text: null };
  const { fixture, list } = await render([
    [{ ...message, labels: [label] }],
    [
      { ...message, id: 2 },
      { ...message, id: 3, labels: [label] },
    ],
    [{ ...message, id: 4 }],
  ]);
  fixture.componentRef.setInput('canMark', true);
  fixture.componentRef.setInput('labels', [
    { ...label, messages: 2 },
    { name: 'Travel', background: null, text: null, messages: 0 },
  ]);
  await fixture.whenStable();
  const marked: unknown[] = [];
  fixture.componentInstance.marked.subscribe((request) => marked.push(request));
  const created: unknown[] = [];
  fixture.componentInstance.labelCreateAsked.subscribe((request) => created.push(request));
  const picks = list.querySelectorAll<HTMLInputElement>('.pick');
  expect(list.querySelector('.bulk')).toBeNull();

  picks[0].dispatchEvent(new Event('change'));
  picks[1].dispatchEvent(new Event('change'));
  await fixture.whenStable();
  expect(list.querySelector('.bulk')?.textContent).toContain('2 chosen');
  list.querySelector<HTMLElement>('.label-chosen')!.click();
  await fixture.whenStable();
  const boxes = list.querySelectorAll<HTMLInputElement>('app-label-picker li input');
  expect([...boxes].map((box) => [box.checked, box.indeterminate])).toEqual([
    [true, false],
    [false, false],
  ]);
  boxes[1].dispatchEvent(new Event('change'));
  const search = list.querySelector<HTMLInputElement>('app-label-picker input[name="label"]')!;
  search.value = 'Urgent';
  search.dispatchEvent(new Event('input'));
  await fixture.whenStable();
  list.querySelector<HTMLElement>('app-label-picker .create')!.click();
  list.querySelector<HTMLElement>('.archive-chosen')!.click();
  await fixture.whenStable();

  expect(marked).toEqual([
    { ids: [1, 2], mark: { kind: 'label', name: 'Travel' }, added: true },
    { ids: [1, 2], mark: { kind: 'inbox' }, added: false },
  ]);
  expect(created).toEqual([{ ids: [1, 2], name: 'Urgent' }]);
  expect(list.querySelector('.bulk')).toBeNull();
});
