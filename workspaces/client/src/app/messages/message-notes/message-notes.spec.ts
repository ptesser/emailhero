import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { MessageNotes } from './message-notes';

const note = { id: 7, body: 'Call back', createdAt: 0 };

async function render() {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(MessageNotes);
  fixture.componentRef.setInput('messageId', 1);
  fixture.componentRef.setInput('notes', [note]);
  await fixture.whenStable();
  const view = fixture.nativeElement as HTMLElement;
  const textarea = view.querySelector('textarea')!;
  textarea.value = ' Pay it ';
  textarea.dispatchEvent(new Event('input'));
  await fixture.whenStable();
  return { fixture, view, textarea };
}

it('keeps what is written until the note is there', async () => {
  const { fixture, view, textarea } = await render();
  const added = vi.fn();
  fixture.componentInstance.added.subscribe(added);

  view.querySelector<HTMLElement>('[type=submit]')!.click();
  await fixture.whenStable();
  expect(added).toHaveBeenCalledWith('Pay it');
  expect(textarea.value).toBe(' Pay it ');

  fixture.componentRef.setInput('notes', [note, { ...note, id: 8, body: 'Pay it' }]);
  await fixture.whenStable();
  expect(textarea.value).toBe('');
});

it('keeps what is written when another note is deleted, not on another message', async () => {
  const { fixture, view, textarea } = await render();
  const deleted = vi.fn();
  fixture.componentInstance.deleted.subscribe(deleted);

  view.querySelector<HTMLElement>('.delete')!.click();
  expect(deleted).toHaveBeenCalledWith(7);
  fixture.componentRef.setInput('notes', []);
  await fixture.whenStable();
  expect(textarea.value).toBe(' Pay it ');

  fixture.componentRef.setInput('messageId', 2);
  await fixture.whenStable();
  expect(textarea.value).toBe('');
});
