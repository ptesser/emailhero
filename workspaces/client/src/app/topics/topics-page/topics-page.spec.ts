import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Account, Desktop, SemanticStatus, Topic } from '../../core/desktop';
import { ViewSettings } from '../../core/view-settings';
import { TopicsPage } from './topics-page';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};
const inbox = { accountId: null, place: 'inbox', label: null, months: 12 };
const ready: SemanticStatus = {
  enabled: true,
  model: 'bge-m3',
  state: 'ready',
  done: 10,
  total: 10,
};
const node = (messageId: number) => ({
  messageId,
  subject: `Conversation ${messageId}`,
  people: ['Bob'],
  messages: 2,
  firstAt: 0,
  lastAt: messageId,
  score: 0.8,
  tag: null,
});
const topic: Topic = {
  nodes: [node(7), node(8), node(9)],
  edges: [
    { from: 0, to: 1, similarity: 0.9, strong: true, sharedPeople: 1 },
    { from: 0, to: 2, similarity: 0.65, strong: false, sharedPeople: 0 },
  ],
};

beforeEach(() => localStorage.clear());

async function render(status: SemanticStatus, lastTopic = 'invoice') {
  localStorage.setItem('topic', lastTopic);
  const findTopic = vi.fn(async () => topic);
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([{ path: '**', children: [] }]),
      {
        provide: Desktop,
        useValue: {
          accounts: async () => [ada],
          gmailLabels: async () => [],
          semanticStatus: async () => status,
          findTopic,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(TopicsPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    page.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  return { fixture, page, click, findTopic };
}

it('sends to the settings that turn the search by meaning on', async () => {
  const { page, findTopic } = await render({ ...ready, enabled: false, state: 'off' });

  expect(page.querySelector('p a[href="/topics/settings"]')?.textContent).toContain('Turn it on');
  expect(findTopic).not.toHaveBeenCalled();
});

it('asks for a topic first', async () => {
  const { page, findTopic } = await render(ready, '');

  expect(page.textContent).toContain('Write a topic');
  expect(findTopic).not.toHaveBeenCalled();
});

it('shows the conversations of the last topic with the shared filters, and opens one', async () => {
  const { page, click, findTopic } = await render({ ...ready, done: 4 });

  expect(page.querySelector<HTMLInputElement>('input[type=search]')!.value).toBe('invoice');
  expect(findTopic).toHaveBeenCalledWith('invoice', inbox);
  expect(page.querySelector('[role=status]')?.textContent).toContain(
    '3 conversations close to the topic',
  );
  expect(page.querySelector('[role=status]')?.textContent).toContain('read 4 of 10');
  expect(page.querySelectorAll('app-topic-graph line')).toHaveLength(1);
  await click('.summary app-choice-group button:last-of-type');
  expect(page.querySelectorAll('app-topic-graph line')).toHaveLength(2);

  await click('app-topic-timeline button');
  expect(page.querySelector('app-topic-links h2')?.textContent).toContain('Conversation 9');
  await click('app-topic-links [tuiButton]');
  expect(TestBed.inject(Router).url).toBe('/messages?message=9');
});

it('remembers the topic for the way back', async () => {
  const { fixture, page } = await render(ready, '');
  const input = page.querySelector<HTMLInputElement>('input[type=search]')!;
  input.value = 'contracts';
  input.dispatchEvent(new Event('input'));

  await vi.waitFor(() => expect(TestBed.inject(ViewSettings).topic()).toBe('contracts'));
  await fixture.whenStable();
  expect(localStorage.getItem('topic')).toBe('contracts');
});

it('tells when Ollama is not ready', async () => {
  const { page } = await render({ ...ready, state: 'not-running' });

  expect(page.textContent).toContain('Ollama is not ready on this computer.');
});
