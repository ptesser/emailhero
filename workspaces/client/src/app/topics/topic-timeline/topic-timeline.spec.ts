import { TestBed } from '@angular/core/testing';
import { TopicNode } from '../../core/desktop';
import { TopicTimeline } from './topic-timeline';

const node = (messageId: number, changes: Partial<TopicNode> = {}): TopicNode => ({
  messageId,
  subject: `Subject ${messageId}`,
  people: ['Bob'],
  messages: 2,
  firstAt: Date.UTC(2026, 11, messageId),
  lastAt: Date.UTC(2026, 11, messageId + 1),
  score: 0.8,
  tag: null,
  ...changes,
});

it('lists the conversations from the latest and picks one by its place in the graph', async () => {
  const fixture = TestBed.createComponent(TopicTimeline);
  fixture.componentRef.setInput('nodes', [
    node(1),
    node(5, { tag: { id: 1, name: 'To pay', color: 1 } }),
    node(3),
  ]);
  fixture.componentRef.setInput('selected', 2);
  const picked = vi.fn();
  fixture.componentInstance.picked.subscribe(picked);
  await fixture.whenStable();
  const buttons = [...(fixture.nativeElement as HTMLElement).querySelectorAll('button')];

  expect(buttons.map((button) => button.querySelector('.subject')?.textContent.trim())).toEqual([
    'Subject 5',
    'Subject 3',
    'Subject 1',
  ]);
  expect(buttons[0].textContent).toContain('To pay');
  expect(buttons[1].getAttribute('aria-current')).toBe('true');

  buttons[0].click();
  expect(picked).toHaveBeenCalledWith(1);
});
