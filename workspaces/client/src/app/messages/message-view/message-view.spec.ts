import { TestBed } from '@angular/core/testing';
import { MessageDetail } from '../../core/desktop';
import { MessageView } from './message-view';

const gmail = 'https://mail.google.com/mail/u/ada@example.com/#all/r1';
const message: MessageDetail = {
  id: 1,
  account: 'ada@example.com',
  senderName: 'Bob Green',
  senderAddress: 'bob@example.com',
  subject: 'Invoice',
  snippet: '',
  sentAt: new Date(2026, 2, 1, 9, 30).getTime(),
  unread: false,
  hasAttachments: true,
  hasNotes: true,
  tags: [{ id: 1, name: 'Urgent', color: 0 }],
  labels: [{ name: 'To pay', background: '#fb4c2f', text: '#ffffff' }],
  starred: true,
  important: false,
  notes: [{ id: 1, body: 'Call back', createdAt: 0 }],
  text: 'Here it is',
  html: null,
  recipients: [
    { kind: 'to', name: 'Ada', address: 'ada@example.com' },
    { kind: 'to', name: '', address: 'eve@example.com' },
  ],
  attachments: [
    {
      fileName: 'a.pdf',
      mimeType: 'application/pdf',
      sizeBytes: 1500,
      isInline: false,
      url: gmail,
    },
    { fileName: 'logo.png', mimeType: 'image/png', sizeBytes: 10, isInline: true, url: gmail },
  ],
  url: gmail,
  canChangeMail: true,
  changePending: false,
};

it('shows the message with its labels and the attachments to open in Gmail', async () => {
  const fixture = TestBed.createComponent(MessageView);
  fixture.componentRef.setInput('message', message);
  fixture.componentRef.setInput('allTags', []);
  fixture.componentRef.setInput('notesOpen', true);
  await fixture.whenStable();
  const view = fixture.nativeElement as HTMLElement;

  expect(view.querySelector('h2')?.textContent).toContain('Invoice');
  expect(view.textContent).toContain('To: Ada, eve@example.com');
  expect(view.textContent).not.toContain('Cc:');
  expect(view.querySelector('app-message-tags')?.textContent).toContain('Urgent');
  expect(view.querySelector('app-message-notes')?.textContent).toContain('Call back');
  expect(view.querySelector('.labels app-gmail-label')?.textContent).toContain('To pay');
  expect(view.querySelector('.labels')?.textContent).toContain('Starred');
  expect(view.querySelector('.labels')?.textContent).not.toContain('Important');
  expect(view.querySelector('.attachments')?.textContent).toMatch(/a\.pdf\s*1\.5 kB/);
  expect(view.textContent).not.toContain('logo.png');
  const links = [...view.querySelectorAll('a')];
  expect(links.map((link) => [link.href, link.target])).toEqual([
    [gmail, '_blank'],
    [gmail, '_blank'],
  ]);
});

it('gives the whole width to the message when the notes are closed, and still counts them', async () => {
  const fixture = TestBed.createComponent(MessageView);
  fixture.componentRef.setInput('message', message);
  fixture.componentRef.setInput('allTags', []);
  fixture.componentRef.setInput('notesOpen', false);
  const toggled = vi.fn();
  fixture.componentInstance.notesToggled.subscribe(toggled);
  await fixture.whenStable();
  const view = fixture.nativeElement as HTMLElement;

  expect(view.querySelector('app-message-notes')).toBeNull();
  const toggle = view.querySelector<HTMLElement>('.notes-toggle')!;
  expect(toggle.textContent?.trim()).toBe('1 note');
  toggle.click();
  expect(toggled).toHaveBeenCalledOnce();
});

it('moves the message to the trash', async () => {
  const fixture = TestBed.createComponent(MessageView);
  fixture.componentRef.setInput('message', message);
  fixture.componentRef.setInput('allTags', []);
  fixture.componentRef.setInput('notesOpen', false);
  const trashed = vi.fn();
  fixture.componentInstance.trashed.subscribe(trashed);
  await fixture.whenStable();

  (fixture.nativeElement as HTMLElement).querySelector<HTMLElement>('.trash')!.click();

  expect(trashed).toHaveBeenCalledOnce();
});

it('answers and forwards, unless the account only reads', async () => {
  const fixture = TestBed.createComponent(MessageView);
  fixture.componentRef.setInput('message', message);
  fixture.componentRef.setInput('allTags', []);
  fixture.componentRef.setInput('notesOpen', false);
  const asked = vi.fn();
  fixture.componentInstance.composeAsked.subscribe(asked);
  await fixture.whenStable();
  const view = fixture.nativeElement as HTMLElement;

  for (const name of ['.reply', '.reply-all', '.forward']) {
    view.querySelector<HTMLElement>(name)!.click();
  }
  expect(asked.mock.calls).toEqual([['reply'], ['replyAll'], ['forward']]);

  fixture.componentRef.setInput('message', { ...message, canChangeMail: false });
  await fixture.whenStable();
  expect(view.querySelector('.reply')).toBeNull();
});
