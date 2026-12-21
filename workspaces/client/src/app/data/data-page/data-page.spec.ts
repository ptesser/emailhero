import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { provideTaiga } from '@taiga-ui/core';
import { ClientSettings } from '../../core/client-settings';
import { Desktop, ImportFile, ImportOutcome } from '../../core/desktop';
import { DataPage } from './data-page';

const file: ImportFile = {
  path: '/tmp/export.zip',
  name: 'export.zip',
  preview: {
    appVersion: '0.1.0',
    createdAt: Date.UTC(2026, 11, 21),
    sections: ['annotations', 'settings'],
    counts: { new: 2, conflicting: 1, orphaned: 0 },
    newAccounts: ['work@example.com'],
  },
};
const outcome: ImportOutcome = {
  counts: { new: 2, conflicting: 1, orphaned: 0 },
  newAccounts: ['work@example.com'],
  backup: '/data/backups/workspace-before-import-1.db',
  clientSettings: { language: 'it' },
};

async function render(desktop: Partial<Desktop> = {}) {
  const calls = {
    exportData: vi.fn(async () => '/tmp/email-enhancer-export.zip'),
    chooseImport: vi.fn(async () => file),
    importData: vi.fn(async () => outcome),
  };
  const settings = { read: vi.fn(() => ({ layout: 'rows' })), restore: vi.fn(), reopen: vi.fn() };
  TestBed.configureTestingModule({
    providers: [
      provideTaiga(),
      provideRouter([]),
      { provide: ClientSettings, useValue: settings },
      {
        provide: Desktop,
        useValue: {
          exportEstimate: async () => ({ annotations: 1000, mail: 5000 }),
          ...calls,
          ...desktop,
        },
      },
    ],
  });
  const fixture = TestBed.createComponent(DataPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const click = async (selector: string) => {
    page.querySelector<HTMLElement>(selector)!.click();
    await fixture.whenStable();
  };
  return { fixture, page, click, settings, ...calls };
}

it('exports with the settings of the window, to the file the user chose', async () => {
  const { page, click, exportData } = await render();

  await click('app-export-form .actions button');

  expect(exportData).toHaveBeenCalledWith(
    expect.objectContaining({
      fileName: expect.stringMatching(/^email-enhancer-export-\d{4}-\d\d-\d\d\.zip$/),
    }),
    { settings: true, accounts: true, mail: false },
    { layout: 'rows' },
  );
  expect(page.querySelector('[role=status]')?.textContent).toContain(
    'Exported to /tmp/email-enhancer-export.zip.',
  );
});

it('previews the file, imports it, and puts back the settings it brings', async () => {
  const { page, click, importData, settings } = await render();

  await click('app-choice-group button:nth-of-type(2)');
  await click('.choose button');
  expect(page.querySelector('app-import-preview')).not.toBeNull();
  await click('app-import-preview .import');

  expect(importData).toHaveBeenCalledWith('/tmp/export.zip', 'keep_newest');
  expect(settings.restore).toHaveBeenCalledWith({ language: 'it' });
  const status = page.querySelector('[role=status]')!.textContent!.replace(/\s+/g, ' ');
  expect(status).toContain('Imported: 2 new, 1 already here, 0 waiting for their mail.');
  expect(status).toContain('workspace-before-import-1.db');
  expect(page.querySelector('a[href="/accounts"]')).not.toBeNull();
  await click('.done button');
  expect(settings.reopen).toHaveBeenCalled();
});

it('changes nothing when the user closes the dialog or gives up', async () => {
  const { page, click, importData } = await render({ chooseImport: async () => null });

  await click('app-choice-group button:nth-of-type(2)');
  await click('.choose button');

  expect(page.querySelector('app-import-preview')).toBeNull();
  expect(importData).not.toHaveBeenCalled();
});

it('explains a file it cannot import', async () => {
  const failing = async () => Promise.reject({ code: 'not-an-export', detail: '' });
  const { page, click } = await render({ chooseImport: failing });

  await click('app-choice-group button:nth-of-type(2)');
  await click('.choose button');

  expect(page.querySelector('[role=alert]')?.textContent).toContain('not an export');
});
