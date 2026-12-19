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
};

async function render(messages: MessageSummary[], total = messages.length) {
  const fixture = TestBed.createComponent(MessageList);
  fixture.componentRef.setInput('messages', messages);
  fixture.componentRef.setInput('total', total);
  await fixture.whenStable();
  return { fixture, list: fixture.nativeElement as HTMLElement };
}

it('tells who wrote, when and what', async () => {
  const { list } = await render([
    message,
    { ...message, id: 2, senderName: '', subject: '', sentAt: Date.now() },
  ]);
  const [first, second] = list.querySelectorAll('li');

  expect(first.textContent).toContain('Bob Green');
  expect(first.querySelector('time')?.textContent).toBe('Mar 1, 2026');
  expect(second.textContent).toContain('bob@example.com');
  expect(second.textContent).toContain('(no subject)');
  expect(second.querySelector('time')?.textContent).toMatch(/^\d+:\d\d/);
});

it('marks unread messages and attachments', async () => {
  const { list } = await render([
    message,
    { ...message, id: 2, unread: true, hasAttachments: true },
  ]);
  const marks = [...list.querySelectorAll('li')].map((item) =>
    [...item.querySelectorAll('[role=img]')].map((mark) => mark.getAttribute('aria-label')),
  );

  expect(marks).toEqual([[], ['With attachments', 'Unread']]);
});

it('opens a message and asks for more only when there are', async () => {
  const { fixture, list } = await render([message], 2);
  const opened = vi.fn();
  const moreAsked = vi.fn();
  fixture.componentInstance.opened.subscribe(opened);
  fixture.componentInstance.moreAsked.subscribe(moreAsked);

  list.querySelector<HTMLElement>('.message')!.click();
  list.querySelector<HTMLElement>('.more')!.click();
  expect(opened).toHaveBeenCalledWith(1);
  expect(moreAsked).toHaveBeenCalledOnce();

  fixture.componentRef.setInput('total', 1);
  await fixture.whenStable();
  expect(list.querySelector('.more')).toBeNull();
});
