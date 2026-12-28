import { TestBed } from '@angular/core/testing';
import { clearMocks, mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { Desktop, errorCode } from './desktop';

afterEach(() => clearMocks());

it('reads the app info from the shell', async () => {
  const info = { version: '0.1.0', workspaceDb: '/data/workspace.db' };
  mockIPC((command) => (command === 'app_info' ? info : undefined));

  expect(await TestBed.inject(Desktop).appInfo()).toEqual(info);
});

it('gives the title bar the theme of the app, or lets macOS choose it', async () => {
  const calls: [string, unknown][] = [];
  mockWindows('main');
  mockIPC((command, args) => void calls.push([command, args]));
  const desktop = TestBed.inject(Desktop);

  await desktop.useWindowTheme('dark');
  await desktop.useWindowTheme(null);

  expect(calls).toEqual([
    ['plugin:window|set_theme', { label: 'main', value: 'dark' }],
    ['plugin:window|set_theme', { label: 'main', value: null }],
  ]);
});

it('calls the account commands with the arguments they expect', async () => {
  const calls: [string, unknown][] = [];
  mockIPC((command, args) => void calls.push([command, args]));
  const desktop = TestBed.inject(Desktop);

  await desktop.setGoogleClient({ clientId: 'c1', clientSecret: null });
  await desktop.connectGoogle('Done');
  await desktop.removeAccount(3, true);
  await desktop.syncAccount(3);
  await desktop.extendSync(3, false);

  expect(calls).toEqual([
    ['set_google_client', { client: { clientId: 'c1', clientSecret: null } }],
    ['connect_google', { landingText: 'Done' }],
    ['remove_account', { id: 3, erase: true }],
    ['sync_account', { id: 3 }],
    ['extend_sync', { id: 3, everything: false }],
  ]);
});

it('calls the export commands with the arguments they expect', async () => {
  const calls: [string, unknown][] = [];
  mockIPC((command, args) => void calls.push([command, args]));
  const desktop = TestBed.inject(Desktop);
  const dialog = { title: 'Export', fileName: 'export.zip' };
  const choice = { settings: true, accounts: false, mail: false };

  await desktop.exportData(dialog, choice, { language: 'it' });
  await desktop.chooseImport({ title: 'Import' });
  await desktop.importData('/tmp/export.zip', 'skip');

  expect(calls).toEqual([
    ['export_data', { dialog, choice, clientSettings: { language: 'it' } }],
    ['choose_import', { dialog: { title: 'Import' } }],
    ['import_data', { path: '/tmp/export.zip', strategy: 'skip' }],
  ]);
});

it('calls the trash commands with the arguments they expect', async () => {
  const calls: [string, unknown][] = [];
  const trashed = { account: 1, messages: ['m1', 'm2'] };
  mockIPC((command, args) => {
    calls.push([command, args]);
    return command === 'trash_messages' ? trashed : undefined;
  });
  const desktop = TestBed.inject(Desktop);

  expect(await desktop.trash(7, true)).toEqual(trashed);
  await desktop.untrash(trashed);

  expect(calls).toEqual([
    ['trash_messages', { id: 7, conversation: true }],
    ['untrash_messages', { trashed }],
  ]);
});

it('calls the label commands with the arguments they expect', async () => {
  const calls: [string, unknown][] = [];
  mockIPC((command, args) => {
    calls.push([command, args]);
    return command === 'mark_conversations' ? [7] : undefined;
  });
  const desktop = TestBed.inject(Desktop);
  const color = { background: '#c9daf8', text: '#1c4587' };

  expect(await desktop.markConversations([7, 8], { kind: 'label', name: 'Clienti' }, true)).toEqual(
    [7],
  );
  await desktop.createLabel('Viaggi', color, { kind: 'of', ids: [7] });
  await desktop.editLabel('Viaggi', 'Lavoro/Viaggi', null);
  await desktop.deleteLabel('Lavoro/Viaggi');
  await desktop.tagToLabel(3, true);

  expect(calls).toEqual([
    ['mark_conversations', { ids: [7, 8], mark: { kind: 'label', name: 'Clienti' }, added: true }],
    ['create_label', { name: 'Viaggi', color, accounts: { kind: 'of', ids: [7] } }],
    ['edit_label', { name: 'Viaggi', newName: 'Lavoro/Viaggi', color: null }],
    ['delete_label', { name: 'Lavoro/Viaggi' }],
    ['tag_to_label', { tag: 3, removeTag: true }],
  ]);
});

it('is not available in a plain browser', () => {
  expect(TestBed.inject(Desktop).available).toBe(false);
});

it('reads the code of a failed command', () => {
  expect(errorCode({ code: 'denied', detail: '' })).toBe('denied');
  expect(errorCode('broken')).toBe('unknown');
});

it('calls the compose commands with the arguments they expect', async () => {
  const calls: [string, unknown][] = [];
  mockIPC((command, args) => void calls.push([command, args]));
  const desktop = TestBed.inject(Desktop);
  const signature = { html: '<b>Ada</b>', onReplies: true };
  const content = {
    kind: 'reply' as const,
    original: 'r1',
    to: ['bob@example.com'],
    cc: [],
    bcc: [],
    subject: 'Re: Fattura',
    html: '<p>Grazie</p>',
    signature: true,
    files: [],
    forwarded: [],
    inlineQuote: false,
  };

  await desktop.setSignature(1, signature);
  await desktop.startDraft('reply', 7, 1);
  await desktop.saveDraft(null, 1, content);
  await desktop.attachFiles({ title: 'Attach' });
  await desktop.detachFile('123');
  await desktop.sendDraft(4, '<p>Grazie</p>');
  await desktop.deleteDraft(4);

  expect(calls).toEqual([
    ['set_signature', { accountId: 1, signature }],
    ['start_draft', { kind: 'reply', messageId: 7, accountId: 1 }],
    ['save_draft', { id: null, accountId: 1, content }],
    ['attach_files', { dialog: { title: 'Attach' } }],
    ['detach_file', { id: '123' }],
    ['send_draft', { id: 4, html: '<p>Grazie</p>' }],
    ['delete_draft', { id: 4 }],
  ]);
});
