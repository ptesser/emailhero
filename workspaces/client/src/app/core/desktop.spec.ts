import { TestBed } from '@angular/core/testing';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { Desktop } from './desktop';

afterEach(() => clearMocks());

it('reads the app info from the shell', async () => {
  const info = { version: '0.1.0', workspaceDb: '/data/workspace.db' };
  mockIPC((command) => (command === 'app_info' ? info : undefined));

  expect(await TestBed.inject(Desktop).appInfo()).toEqual(info);
});

it('is not available in a plain browser', () => {
  expect(TestBed.inject(Desktop).available).toBe(false);
});
