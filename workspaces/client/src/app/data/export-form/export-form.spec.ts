import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { ExportForm, readableSize } from './export-form';

async function render() {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(ExportForm);
  fixture.componentRef.setInput('estimate', { annotations: 200_000, mail: 900_000_000 });
  const exported = vi.fn();
  fixture.componentInstance.exported.subscribe(exported);
  await fixture.whenStable();
  const form = fixture.nativeElement as HTMLElement;
  const boxes = [...form.querySelectorAll<HTMLInputElement>('input[type=checkbox]')];
  return { fixture, form, boxes, exported };
}

it('always takes the tags and notes, and the other parts as chosen', async () => {
  const { fixture, form, boxes, exported } = await render();
  expect(boxes.map((box) => [box.checked, box.disabled])).toEqual([
    [true, true],
    [true, false],
    [true, false],
    [false, false],
  ]);
  expect(form.querySelector('.actions')?.textContent).toContain('204 kB');

  boxes[2].click();
  boxes[3].click();
  await fixture.whenStable();
  expect(form.querySelector('.actions')?.textContent).toContain('900 MB');
  form.querySelector<HTMLButtonElement>('button')!.click();

  expect(exported).toHaveBeenCalledWith({ settings: true, accounts: false, mail: true });
});

it('writes sizes as people read them', () => {
  expect(['en-US', 'it'].map((locale) => readableSize(1_234_000_000, locale))).toEqual([
    '1.2 GB',
    '1,2 GB',
  ]);
  expect(readableSize(10, 'en-US')).toBe('1 kB');
});
