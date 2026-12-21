import { TestBed } from '@angular/core/testing';
import { TopicNode } from '../../core/desktop';
import { TopicLinks } from './topic-links';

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

async function render(selected: number) {
  const fixture = TestBed.createComponent(TopicLinks);
  fixture.componentRef.setInput('nodes', [
    node(1, { people: ['Bob', 'Eve', 'Ann', 'Max'], messages: 1, score: 0.834 }),
    node(2),
    node(3, { subject: '' }),
  ]);
  fixture.componentRef.setInput('edges', [
    { from: 0, to: 1, similarity: 0.66, strong: false, sharedPeople: 0 },
    { from: 2, to: 0, similarity: 0.9, strong: true, sharedPeople: 2 },
  ]);
  fixture.componentRef.setInput('selected', selected);
  await fixture.whenStable();
  return { fixture, links: fixture.nativeElement as HTMLElement };
}

it('tells about the conversation and opens it', async () => {
  const { fixture, links } = await render(0);
  const opened = vi.fn();
  fixture.componentInstance.opened.subscribe(opened);
  const text = links.textContent.replace(/\s+/g, ' ');

  expect(text).toContain('Subject 1');
  expect(text).toContain('Bob, Eve, Ann and 1 more · 1 message');
  expect(text).toContain('Close to the topic: 83%');
  links.querySelector<HTMLElement>('[tuiButton]')!.click();
  expect(opened).toHaveBeenCalledWith(1);
});

it('lists the similar ones, closest first, with why', async () => {
  const { fixture, links } = await render(0);
  const picked = vi.fn();
  fixture.componentInstance.picked.subscribe(picked);
  const items = [...links.querySelectorAll('.link')].map((item) =>
    [...item.querySelectorAll('span')].map((part) => part.textContent.replace(/\s+/g, ' ').trim()),
  );

  expect(items).toEqual([
    ['(no subject)', 'Similar at 90% · 2 people in common'],
    ['Subject 2', 'Similar at 66%'],
  ]);
  links.querySelector<HTMLElement>('.link')!.click();
  expect(picked).toHaveBeenCalledWith(2);
});

it('says when nothing is similar', async () => {
  const { links } = await render(1);
  expect(links.querySelectorAll('li')).toHaveLength(1);

  const alone = TestBed.createComponent(TopicLinks);
  alone.componentRef.setInput('nodes', [node(1)]);
  alone.componentRef.setInput('edges', []);
  alone.componentRef.setInput('selected', 0);
  await alone.whenStable();
  expect((alone.nativeElement as HTMLElement).textContent).toContain(
    'No similar conversation among these.',
  );
});
