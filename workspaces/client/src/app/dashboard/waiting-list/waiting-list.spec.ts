import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { WaitingThread } from '../../core/desktop';
import { WaitingList } from './waiting-list';

const day = 24 * 60 * 60 * 1000;
const thread = (messageId: number, changes: Partial<WaitingThread> = {}): WaitingThread => ({
  messageId,
  subject: `Subject ${messageId}`,
  person: 'Bob',
  sentAt: Date.now() - messageId * day,
  byLabel: false,
  ...changes,
});

async function render(threads: WaitingThread[], showReason = false) {
  TestBed.configureTestingModule({ providers: [provideRouter([])] });
  const fixture = TestBed.createComponent(WaitingList);
  fixture.componentRef.setInput('waiting', { total: threads.length, threads });
  fixture.componentRef.setInput('showReason', showReason);
  await fixture.whenStable();
  return { fixture, list: fixture.nativeElement as HTMLElement };
}

it('tells who, since when, and opens the message', async () => {
  const { list } = await render([thread(0), thread(3, { subject: '' })]);
  const [first, second] = list.querySelectorAll('li');

  expect(first.textContent).toContain('today');
  expect(first.textContent).not.toContain('asks something');
  expect(first.querySelector('a')?.getAttribute('href')).toBe('/messages?message=0');
  expect(second.textContent).toContain('(no subject)');
  expect(second.textContent).toContain('3 days');
});

it('tells the reason when asked', async () => {
  const { list } = await render([thread(1), thread(2, { byLabel: true })], true);

  expect(list.textContent).toMatch(/asks something.*has the label/s);
});

it('shows a few, then all', async () => {
  const { fixture, list } = await render([1, 2, 3, 4, 5, 6, 7].map((id) => thread(id)));
  expect(list.querySelectorAll('li')).toHaveLength(5);

  list.querySelector('button')!.click();
  await fixture.whenStable();

  expect(list.querySelectorAll('li')).toHaveLength(7);
  expect(list.querySelector('button')).toBeNull();
});
