import { TestBed } from '@angular/core/testing';
import { RowActions } from './row-actions';

async function render(unread: boolean, conversation = false) {
  const fixture = TestBed.createComponent(RowActions);
  fixture.componentRef.setInput('unread', unread);
  fixture.componentRef.setInput('url', 'https://mail.google.com/mail/#all/r1');
  fixture.componentRef.setInput('conversation', conversation);
  await fixture.whenStable();
  const actions = fixture.nativeElement as HTMLElement;
  const readChanged = vi.fn();
  const trashed = vi.fn();
  fixture.componentInstance.readChanged.subscribe(readChanged);
  fixture.componentInstance.trashed.subscribe(trashed);
  return { actions, readChanged, trashed };
}

it('marks the message read, opens it in Gmail and deletes it', async () => {
  const { actions, readChanged, trashed } = await render(true);
  const gmail = actions.querySelector<HTMLAnchorElement>('.gmail')!;

  expect(actions.querySelector('.read')?.textContent).toContain('Mark as read');
  expect([gmail.href, gmail.target]).toEqual(['https://mail.google.com/mail/#all/r1', '_blank']);
  expect(actions.querySelector('.trash')?.textContent).toContain('Delete the message');
  actions.querySelector<HTMLElement>('.read')!.click();
  actions.querySelector<HTMLElement>('.trash')!.click();

  expect(readChanged).toHaveBeenCalledExactlyOnceWith(false);
  expect(trashed).toHaveBeenCalledOnce();
});

it('speaks of the whole conversation, and marks it unread', async () => {
  const { actions, readChanged } = await render(false, true);

  expect(actions.querySelector('.trash')?.textContent).toContain('Delete the conversation');
  actions.querySelector<HTMLElement>('.read')!.click();

  expect(readChanged).toHaveBeenCalledExactlyOnceWith(true);
});
