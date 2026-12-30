import { TestBed } from '@angular/core/testing';
import { MessageSummary } from '../../core/desktop';
import { MessageRow } from './message-row';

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

function render(mail: MessageSummary): HTMLElement {
  const fixture = TestBed.createComponent(MessageRow);
  fixture.componentRef.setInput('message', mail);
  fixture.detectChanges();
  return fixture.nativeElement;
}

const marks = (row: HTMLElement) =>
  [...row.querySelectorAll('.marks [role=img]')].map((mark) => mark.getAttribute('aria-label'));

it('shows the Gmail labels and whether the message is starred or important', () => {
  const row = render({
    ...message,
    labels: [
      { name: 'Clienti', background: '#16a765', text: '#ffffff' },
      { name: 'Viaggi', background: null, text: null },
    ],
    starred: true,
    important: true,
  });

  const labels = [...row.querySelectorAll('app-gmail-label')].map((label) =>
    label.textContent?.trim(),
  );
  expect(labels).toEqual(['Clienti', 'Viaggi']);
  expect(marks(row)).toEqual(['Important', 'Starred']);
});

it('shows neither labels nor marks when Gmail has none', () => {
  const row = render(message);

  expect(row.querySelector('.extras')).toBeNull();
  expect(marks(row)).toEqual([]);
});

it('tells how many messages the conversation has, in words under it or as a number beside the sender', () => {
  const fixture = TestBed.createComponent(MessageRow);
  fixture.componentRef.setInput('message', message);
  fixture.componentRef.setInput('replies', 32);
  const toggled = vi.fn();
  fixture.componentInstance.toggled.subscribe(toggled);
  fixture.detectChanges();
  const row: HTMLElement = fixture.nativeElement;
  const replies = () => row.querySelector<HTMLElement>('.replies')!;
  expect(replies().textContent?.trim()).toBe('32 messages');
  expect(replies().classList).not.toContain('compact');

  fixture.componentRef.setInput('layout', 'rows');
  fixture.detectChanges();
  expect(replies().textContent?.trim()).toBe('32');
  expect(replies().getAttribute('aria-label')).toBe('32 messages');
  expect(replies().classList).toContain('compact');
  replies().click();
  expect(toggled).toHaveBeenCalledOnce();

  fixture.componentRef.setInput('replies', 1);
  fixture.detectChanges();
  expect(row.querySelector('.replies')).toBeNull();
});
