import { TestBed } from '@angular/core/testing';
import { TopicEdge, TopicNode } from '../../core/desktop';
import { layOut, TopicGraph } from './topic-graph';

const node = (messageId: number, changes: Partial<TopicNode> = {}): TopicNode => ({
  messageId,
  subject: `Subject ${messageId}`,
  people: ['Bob'],
  messages: 2,
  firstAt: messageId * 1000,
  lastAt: messageId * 2000,
  score: 0.8,
  tag: null,
  ...changes,
});

const edge = (from: number, to: number, similarity: number): TopicEdge => ({
  from,
  to,
  similarity,
  strong: similarity >= 0.75,
  sharedPeople: 0,
});

it('keeps every conversation inside the plot, the similar ones closer', () => {
  const nodes = [1, 2, 3, 4].map((id) => node(id));
  const points = layOut(nodes, [edge(0, 1, 0.95), edge(2, 3, 0.62)]);
  const distance = (a: number, b: number) =>
    Math.hypot(points[a].x - points[b].x, points[a].y - points[b].y);

  for (const { x, y } of points) {
    expect(x).toBeGreaterThanOrEqual(8);
    expect(x).toBeLessThanOrEqual(92);
    expect(y).toBeGreaterThanOrEqual(8);
    expect(y).toBeLessThanOrEqual(92);
  }
  expect(distance(0, 1)).toBeLessThan(distance(2, 3));
  expect(layOut([node(1)], [])).toEqual([{ x: 50, y: 50 }]);
});

it('names the chosen conversation and only its closest links', async () => {
  const fixture = TestBed.createComponent(TopicGraph);
  fixture.componentRef.setInput(
    'nodes',
    [1, 2, 3, 4, 5, 6, 7].map((id) => node(id)),
  );
  fixture.componentRef.setInput(
    'edges',
    [1, 2, 3, 4, 5, 6].map((to) => edge(0, to, 0.6 + to * 0.05)),
  );
  fixture.componentRef.setInput('selected', 0);
  await fixture.whenStable();
  const buttons = [...(fixture.nativeElement as HTMLElement).querySelectorAll('button')];

  expect(buttons.map((button) => button.classList.contains('unnamed'))).toEqual([
    false,
    true,
    true,
    false,
    false,
    false,
    false,
  ]);
  expect(buttons.some((button) => button.classList.contains('faded'))).toBe(false);
});

it('shows the conversations, highlights the chosen one and its links, and picks another', async () => {
  const fixture = TestBed.createComponent(TopicGraph);
  fixture.componentRef.setInput('nodes', [node(1), node(2, { subject: '' }), node(3)]);
  fixture.componentRef.setInput('edges', [edge(0, 1, 0.8)]);
  fixture.componentRef.setInput('selected', 0);
  const picked = vi.fn();
  fixture.componentInstance.picked.subscribe(picked);
  await fixture.whenStable();
  const graph = fixture.nativeElement as HTMLElement;
  const buttons = [...graph.querySelectorAll('button')];

  expect(buttons.map((button) => button.getAttribute('aria-pressed'))).toEqual([
    'true',
    'false',
    'false',
  ]);
  expect(buttons[1].textContent).toContain('(no subject)');
  expect(buttons[0].textContent).toContain('2 messages');
  expect(buttons.map((button) => button.classList.contains('faded'))).toEqual([false, false, true]);
  expect(buttons.map((button) => button.classList.contains('unnamed'))).toEqual([
    false,
    false,
    true,
  ]);
  expect(graph.querySelector('line')?.classList).toContain('near');

  buttons[2].click();
  expect(picked).toHaveBeenCalledWith(2);
});
