import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Account, Desktop, GoogleClientInfo } from '../../core/desktop';
import { AccountsPage } from './accounts-page';

const ada: Account = {
  id: 1,
  provider: 'gmail',
  email: 'ada@example.com',
  connected: true,
  canChangeMail: true,
};

async function render(desktop: Partial<Desktop>, client: GoogleClientInfo | null) {
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      {
        provide: Desktop,
        useValue: {
          googleClient: async () => client,
          accounts: async () => [ada],
          syncStatus: async () => [],
          signature: async () => ({ html: '', onReplies: false }),
          ...desktop,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(AccountsPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    page.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  return { fixture, page, click };
}

const client = { clientId: 'c1', hasSecret: true };

it('asks for the Google client before anything else', async () => {
  const { page } = await render({}, null);

  expect(page.querySelector('app-google-client-form')).not.toBeNull();
  expect(page.querySelector('.connect')).toBeNull();
});

it('connects an account and shows it', async () => {
  const bob = { ...ada, id: 2, email: 'bob@example.com' };
  const accounts = [ada];
  const connectGoogle = vi.fn(async () => (accounts.push(bob), bob));
  const { page, click } = await render(
    { connectGoogle, accounts: async () => [...accounts] },
    client,
  );
  expect(page.textContent).not.toContain('bob@example.com');

  await click('.connect');

  expect(page.textContent).toContain('bob@example.com');
});

it('lets the user give up while the browser is open, without an error', async () => {
  let refuse: (error: unknown) => void = () => undefined;
  const { fixture, page, click } = await render(
    {
      connectGoogle: () => new Promise((_, reject) => (refuse = reject)),
      cancelSignIn: async () => refuse({ code: 'cancelled' }),
    },
    client,
  );

  await click('.connect');
  expect(page.querySelector('[role=status]')).not.toBeNull();
  await click('.cancel');
  await fixture.whenStable();

  expect(page.querySelector('.connect')).not.toBeNull();
  expect(page.querySelector('[role=alert]')).toBeNull();
});

it('explains why an account was not connected', async () => {
  const { page, click } = await render(
    { connectGoogle: () => Promise.reject({ code: 'api-disabled' }) },
    client,
  );

  await click('.connect');

  expect(page.querySelector('[role=alert]')?.textContent).toContain('Gmail API');
});

it('explains why the accounts cannot be shown', async () => {
  const { page } = await render({ accounts: () => Promise.reject({ code: 'storage' }) }, client);

  expect(page.querySelector('[role=alert]')?.textContent).toContain('local data');
});

it('removes an account with the choice about its data', async () => {
  const removeAccount = vi.fn(async () => undefined);
  const { click } = await render({ removeAccount }, client);

  await click('.remove');
  await click('.erase');

  expect(removeAccount).toHaveBeenCalledWith(1, true);
});

it('shows how the sync goes and extends it on request', async () => {
  const extendSync = vi.fn(async () => undefined);
  const sync = {
    accountId: 1,
    running: false,
    error: null,
    messages: 1200,
    pending: 0,
    since: 1,
    lastSyncedAt: 1,
    changes: 0,
  };
  const { page, click } = await render({ extendSync, syncStatus: async () => [sync] }, client);
  expect(page.textContent).toContain('1,200');

  await click('.extend-all');

  expect(extendSync).toHaveBeenCalledWith(1, true);
});

it('writes the signature of an account', async () => {
  const setSignature = vi.fn(async () => undefined);
  const { page, click } = await render({ setSignature }, client);

  await click('app-account-item .sign');
  page.querySelector<HTMLButtonElement>('app-signature-form button[type="submit"]')!.click();
  await new Promise((resolve) => setTimeout(resolve));

  expect(setSignature).toHaveBeenCalledExactlyOnceWith(1, { html: '', onReplies: false });
});
