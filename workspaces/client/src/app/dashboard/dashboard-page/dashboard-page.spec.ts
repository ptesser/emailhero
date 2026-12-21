import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { Account, Dashboard, Desktop } from '../../core/desktop';
import { MailFilters } from '../../core/mail-filters';
import { choose, menu } from '../../shared/choice-select/choice-select.testing';
import { labelMenus, pickLabel } from '../../shared/label-select/label-select.testing';
import { DashboardPage } from './dashboard-page';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};
const work: Account = { ...ada, id: 2, email: 'work@example.com' };
const figures: Dashboard = {
  since: '2026-01-01',
  days: 100,
  received: 2000,
  sent: 300,
  unread: 42,
  replyMinutes: 150,
  months: [{ month: '2026-01', received: 2000, sent: 300 }],
  senders: [{ name: 'Bob', address: 'bob@example.com', messages: 90 }],
  arrivals: Array.from({ length: 7 }, () => Array<number>(12).fill(0)),
  waitingForUser: { total: 60, threads: [] },
  waitingForOthers: { total: 0, threads: [] },
  tags: [{ tag: { id: 1, name: 'To pay', color: 0 }, messages: 4 }],
  labels: [{ name: 'Clienti/Alfa', background: null, text: null, messages: 7 }],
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
  return { fixture, page, dashboard };
}

it('shows the figures', async () => {
  const { page } = await render();
  const tiles = [...page.querySelectorAll('app-stat-tile')].map((tile) => tile.textContent);

  expect(tiles[0]).toContain('2,000');
  expect(tiles[0]).toContain('about 20 a day');
  expect(tiles[2]).toContain('42');
  expect(tiles[3]).toContain('60');
  expect(tiles[4]).toContain('3 hours');
});

it('links each figure to its messages, which the same filters narrow', async () => {
  const { page } = await render();

  const links = [...page.querySelectorAll('app-bar-list a')].map(
    (link) => new URL(link.getAttribute('href')!, 'http://app').searchParams,
  );
  expect(links.map((link) => [link.get('query'), link.get('account')])).toEqual([
    ['from:bob@example.com', null],
    ['tag:"To pay"', null],
    ['label:"Clienti/Alfa"', null],
  ]);
});

it('reads the figures again with the shared filters or another waiting label', async () => {
  const { fixture, dashboard } = await render();
  const filters = { accountId: null, place: 'inbox', label: null, months: 12 };
  expect(dashboard).toHaveBeenLastCalledWith(filters, null);

  choose(menu(fixture, 'Account'), 'work@example.com');
  choose(menu(fixture, 'Period'), '3 months');
  pickLabel(labelMenus(fixture)[0], 'To chase');
  await fixture.whenStable();
  const chosen = { accountId: 2, place: 'inbox', label: 'To chase', months: 3 };
  expect(dashboard).toHaveBeenLastCalledWith(chosen, null);
  expect(TestBed.inject(MailFilters).chosen()).toEqual(chosen);

  pickLabel(labelMenus(fixture)[1], 'To chase');
  await fixture.whenStable();
  expect(dashboard).toHaveBeenLastCalledWith(chosen, 'To chase');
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

it('leaves out the tags and the labels when there are none, so that no card is empty', async () => {
  const text = (await render()).page.textContent;
  expect(text).toContain('Messages by tag');
  expect(text).toContain('By Gmail label');

  TestBed.resetTestingModule();
  const { page } = await render({
    dashboard: async () => ({ ...figures, tags: [], labels: [] }),
  });
  expect(page.textContent).not.toContain('Messages by tag');
  expect(page.textContent).not.toContain('By Gmail label');
});
