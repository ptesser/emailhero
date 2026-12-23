import { TestBed } from '@angular/core/testing';
import { ForwardedFile, MAX_MAIL_BYTES, OutgoingFile } from '../../core/desktop';
import { OutgoingFiles } from './outgoing-files';

async function render(files: OutgoingFile[], forwarded: ForwardedFile[]) {
  const fixture = TestBed.createComponent(OutgoingFiles);
  fixture.componentRef.setInput('files', files);
  fixture.componentRef.setInput('forwarded', forwarded);
  await fixture.whenStable();
  const list = fixture.nativeElement as HTMLElement;
  const removed = vi.fn();
  const forwardRemoved = vi.fn();
  fixture.componentInstance.removed.subscribe(removed);
  fixture.componentInstance.forwardRemoved.subscribe(forwardRemoved);
  return { list, removed, forwardRemoved };
}

const note: OutgoingFile = { id: '1', name: 'note.txt', sizeBytes: 1500 };
const invoice: ForwardedFile = { name: 'a.pdf', mimeType: 'application/pdf', sizeBytes: 500 };

it('lists the files with what they weigh, and takes one away', async () => {
  const { list, removed, forwardRemoved } = await render([note], [invoice]);

  expect(list.textContent).toContain('note.txt');
  expect(list.querySelector('.total')?.textContent).toContain('2 kB of 25 MB');
  const buttons = list.querySelectorAll<HTMLButtonElement>('li button');
  buttons[0].click();
  buttons[1].click();

  expect(forwardRemoved).toHaveBeenCalledExactlyOnceWith(invoice);
  expect(removed).toHaveBeenCalledExactlyOnceWith(note);
});

it('warns when the files weigh more than Gmail accepts', async () => {
  const { list } = await render([{ ...note, sizeBytes: MAX_MAIL_BYTES + 1 }], []);

  expect(list.querySelector('.total.over')?.getAttribute('role')).toBe('alert');
  expect(list.textContent).toContain('more than the 25 MB');
});

it('shows nothing without files', async () => {
  const { list } = await render([], []);
  expect(list.textContent?.trim()).toBe('');
});
