import { TestBed } from '@angular/core/testing';
import { AccountSync } from '../../core/desktop';
import { AccountSyncView } from './account-sync';

const idle: AccountSync = {
  accountId: 1,
  running: false,
  error: null,
  messages: 1200,
  pending: 0,
  since: Date.UTC(2025, 11, 19, 12),
  lastSyncedAt: null,
  changes: 0,
};

async function render(changes: Partial<AccountSync> = {}) {
  const fixture = TestBed.createComponent(AccountSyncView);
  fixture.componentRef.setInput('sync', { ...idle, ...changes });
  await fixture.whenStable();
  return { fixture, view: fixture.nativeElement as HTMLElement };
}

it('tells how much mail is here and from when', async () => {
  const { view } = await render();

  expect(view.textContent).toContain('1,200');
  expect(view.textContent).toContain('Dec 19, 2025');
  expect(view.querySelector('[role=status]')).toBeNull();
});

it('estimates how long the download takes', async () => {
  const { view } = await render({ running: true, pending: 1000 });

  expect(view.querySelector('[role=status]')?.textContent).toContain('1,000, about 12 min');
  expect(view.querySelector('.start')).toBeNull();
});

it('shows why a sync failed', async () => {
  const { view } = await render({ error: 'expired' });

  expect(view.querySelector('[role=alert]')?.textContent).toContain('Connect it again');
});

it('offers older mail until there is no more to ask for', async () => {
  const { fixture, view } = await render();
  const asked: boolean[] = [];
  fixture.componentInstance.extended.subscribe(({ everything }) => asked.push(everything));
  view.querySelector<HTMLElement>('.extend-year')!.click();
  view.querySelector<HTMLElement>('.extend-all')!.click();
  expect(asked).toEqual([false, true]);

  fixture.componentRef.setInput('sync', { ...idle, since: 0 });
  await fixture.whenStable();
  expect(view.querySelector('.extend-all')).toBeNull();
});
