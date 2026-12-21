import { TestBed } from '@angular/core/testing';
import { ReadState } from './read-state';

async function render(unread: boolean, canChangeMail: boolean, pending: boolean) {
  const fixture = TestBed.createComponent(ReadState);
  fixture.componentRef.setInput('unread', unread);
  fixture.componentRef.setInput('canChangeMail', canChangeMail);
  fixture.componentRef.setInput('pending', pending);
  const changed: boolean[] = [];
  fixture.componentInstance.changed.subscribe((value) => changed.push(value));
  await fixture.whenStable();
  const element = fixture.nativeElement as HTMLElement;
  const parts = [...element.querySelectorAll('p span')].map((span) => span.textContent);
  return { status: parts.join(' '), element, changed };
}

it.each([
  [false, true, false, 'Read. The same on Gmail.'],
  [false, true, true, 'Read. Gmail learns it at the next sync.'],
  [true, false, true, 'Unread. Gmail learns it once you connect the account again.'],
])('tells whether Gmail knows: unread %s, can change %s, pending %s', async (...args) => {
  const [unread, canChangeMail, pending, text] = args;
  const { status } = await render(unread, canChangeMail, pending);
  expect(status).toBe(text);
});

it('switches to the other state', async () => {
  const { element, changed } = await render(false, true, false);

  expect(element.querySelector('button')?.textContent).toContain('Mark as unread');
  element.querySelector('button')!.click();

  expect(changed).toEqual([true]);
});
