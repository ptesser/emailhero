import { TestBed } from '@angular/core/testing';
import { LabelPicker } from './label-picker';

it('picks a label or none', async () => {
  const fixture = TestBed.createComponent(LabelPicker);
  fixture.componentRef.setInput('labels', ['To chase', 'Work']);
  fixture.componentRef.setInput('selected', 'Work');
  const picked = vi.fn();
  fixture.componentInstance.picked.subscribe(picked);
  await fixture.whenStable();
  const select = (fixture.nativeElement as HTMLElement).querySelector('select')!;
  expect(select.value).toBe('Work');

  for (const value of ['To chase', '']) {
    select.value = value;
    select.dispatchEvent(new Event('change'));
  }

  expect(picked.mock.calls).toEqual([['To chase'], [null]]);
});
