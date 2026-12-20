import { TestBed } from '@angular/core/testing';
import { AccountSync } from '../../core/desktop';
import { SyncNote } from './sync-note';

const minutesAgo = (minutes: number) => Date.now() - minutes * 60_000;
const sync = (change: Partial<AccountSync>): AccountSync => ({
  accountId: 1,
  running: false,
  error: null,
  messages: 10,
  pending: 0,
  since: 0,
  lastSyncedAt: minutesAgo(2),
  ...change,
});

async function text(...syncs: AccountSync[]) {
  const fixture = TestBed.createComponent(SyncNote);
  fixture.componentRef.setInput('syncs', syncs);
  await fixture.whenStable();
  return (fixture.nativeElement as HTMLElement).textContent?.trim();
}

it('tells the age of the account updated longest ago', async () => {
  expect(await text(sync({}))).toBe('Mail updated: 2 minutes ago');
  expect(await text(sync({}), sync({ lastSyncedAt: minutesAgo(180) }))).toBe(
    'Mail updated: 3 hours ago',
  );
});

it('tells when mail is being downloaded, and nothing before the first sync', async () => {
  expect(await text(sync({ running: true, pending: 5 }))).toBe('Downloading your mail…');
  expect(await text(sync({ lastSyncedAt: null }))).toBe('');
  expect(await text()).toBe('');
});
