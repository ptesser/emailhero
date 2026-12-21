import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { ImportFile } from '../../core/desktop';
import { ImportPreviewView } from './import-preview';

const file: ImportFile = {
  path: '/tmp/email-enhancer-export-2026-12-21.zip',
  name: 'email-enhancer-export-2026-12-21.zip',
  preview: {
    appVersion: '0.1.0',
    createdAt: Date.UTC(2026, 11, 21, 12),
    sections: ['annotations', 'mail'],
    counts: { new: 128, conflicting: 3, orphaned: 5 },
    newAccounts: ['ada@example.com'],
  },
};

async function render(shown = file) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(ImportPreviewView);
  fixture.componentRef.setInput('file', shown);
  const imported = vi.fn();
  const cancelled = vi.fn();
  fixture.componentInstance.imported.subscribe(imported);
  fixture.componentInstance.cancelled.subscribe(cancelled);
  await fixture.whenStable();
  return { fixture, view: fixture.nativeElement as HTMLElement, imported, cancelled };
}

it('tells what the import would do', async () => {
  const { view } = await render();
  const text = view.textContent!.replace(/\s+/g, ' ');

  expect(text).toContain('exported on December 21, 2026');
  expect([...view.querySelectorAll('.counts strong')].map((n) => n.textContent)).toEqual([
    '128',
    '3',
    '5',
  ]);
  expect(text).toContain('Accounts to connect again afterwards: ada@example.com.');
  expect(text).toContain('The copy of the mail stays in the file.');
  expect(text).not.toContain('already here.');
});

it('imports with the newest by default, or as chosen, or gives up', async () => {
  const { fixture, view, imported, cancelled } = await render();
  const radios = [...view.querySelectorAll<HTMLInputElement>('input[type=radio]')];
  expect(radios.map((radio) => radio.checked)).toEqual([true, false, false]);
  const importButton = view.querySelector<HTMLButtonElement>('.import')!;

  importButton.click();
  radios[2].click();
  await fixture.whenStable();
  importButton.click();
  view.querySelector<HTMLButtonElement>('.actions button:last-child')!.click();

  expect(imported.mock.calls).toEqual([['keep_newest'], ['overwrite']]);
  expect(cancelled).toHaveBeenCalledOnce();
});

it('says when everything is already here', async () => {
  const same = {
    ...file,
    preview: { ...file.preview, counts: { new: 0, conflicting: 0, orphaned: 0 }, newAccounts: [] },
  };
  const { view } = await render(same);

  expect(view.textContent).toContain('Everything in the file is already here.');
});
