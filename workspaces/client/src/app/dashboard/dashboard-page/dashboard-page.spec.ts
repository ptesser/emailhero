import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Account, Dashboard, Desktop } from '../../core/desktop';
import { DashboardPage } from './dashboard-page';

const ada: Account = { id: 1, provider: 'gmail', email: 'ada@example.com', connected: true };
const work: Account = { ...ada, id: 2, email: 'work@example.com' };
const figures: Dashboard = {
  since: '2026-01-01',
  days: 100,
  received: 2000,
  sent: 300,
  replyMinutes: 150,
  months: [{ month: '2026-01', received: 2000, sent: 300 }],
  senders: [{ name: 'Bob', address: 'bob@example.com', messages: 90 }],
  arrivals: Array.from({ length: 7 }, () => Array<number>(12).fill(0)),
  waitingForUser: { total: 60, threads: [] },
  waitingForOthers: { total: 0, threads: [] },
  tags: [{ tag: { id: 1, name: 'To pay', color: 0 }, messages: 4 }],
};

beforeEach(() => localStorage.clear());

async function render(desktop: Partial<Desktop> = {}) {
  const dashboard = vi.fn(async () => figures);
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([]),
      {
        provide: Desktop,
        useValue: {
          accounts: async () => [ada, work],
          gmailLabels: async () => [
            { name: 'To chase', background: null, text: null, messages: 1 },
          ],
          dashboard,
          ...desktop,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(DashboardPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const choose = async (select: number, value: string) => {
    const field = page.querySelectorAll('select')[select];
    field.value = value;
    field.dispatchEvent(new Event('change'));
    await fixture.whenStable();
  };
  return { page, dashboard, choose };
}

it('shows the figures', async () => {
  const { page } = await render();
  const tiles = [...page.querySelectorAll('app-stat-tile')].map((tile) => tile.textContent);

  expect(tiles[0]).toContain('2,000');
  expect(tiles[0]).toContain('about 20 a day');
  expect(tiles[2]).toContain('60');
  expect(tiles[3]).toContain('3 hours');
});

it('links each figure to its messages in the same period and account', async () => {
  const { page, choose } = await render();
  await choose(1, '2');

  const links = [...page.querySelectorAll('app-bar-list a')].map(
    (link) => new URL(link.getAttribute('href')!, 'http://app').searchParams,
  );
  expect(links.map((link) => [link.get('query'), link.get('account')])).toEqual([
    ['from:bob@example.com after:2026-01-01', '2'],
    ['tag:"To pay" after:2026-01-01', '2'],
  ]);
});

it('reads the figures again for another period, account or label', async () => {
  const { dashboard, choose } = await render();
  expect(dashboard).toHaveBeenLastCalledWith(null, 12, null);

  await choose(0, '3');
  expect(dashboard).toHaveBeenLastCalledWith(null, 3, null);

  await choose(2, 'To chase');
  expect(dashboard).toHaveBeenLastCalledWith(null, 3, 'To chase');
});

it('sends to the accounts when none is connected', async () => {
  const { page } = await render({ accounts: async () => [] });

  expect(page.querySelector('a')?.getAttribute('href')).toBe('/accounts');
  expect(page.querySelector('app-stat-tile')).toBeNull();
});

it('explains why there are no figures', async () => {
  const { page } = await render({ dashboard: () => Promise.reject({ code: 'storage' }) });

  expect(page.querySelector('[role=alert]')?.textContent).toContain('local data');
});

it('leaves out the tags when there are none, so that no card is empty', async () => {
  expect((await render()).page.textContent).toContain('Messages by tag');

  TestBed.resetTestingModule();
  const { page } = await render({ dashboard: async () => ({ ...figures, tags: [] }) });
  expect(page.textContent).not.toContain('Messages by tag');
});
