import { TestBed } from '@angular/core/testing';
import { ChoiceSelect } from './choice-select';

it('shows the choice in use and hands over the value of another one', async () => {
  const fixture = TestBed.createComponent(ChoiceSelect<number | null>);
  fixture.componentRef.setInput('label', 'Account');
  fixture.componentRef.setInput('choices', [
    { value: null, name: 'All' },
    { value: 7, name: 'Ada' },
  ]);
  fixture.componentRef.setInput('selected', 7);
  const chosen = vi.fn();
  fixture.componentInstance.chosen.subscribe(chosen);
  await fixture.whenStable();
  const select = (fixture.nativeElement as HTMLElement).querySelector('select')!;
  expect(select.ariaLabel ?? select.getAttribute('aria-label')).toBe('Account');
  expect(select.selectedIndex).toBe(1);

  for (const index of [0, 1]) {
    select.selectedIndex = index;
    select.dispatchEvent(new Event('change'));
  }

  expect(chosen.mock.calls).toEqual([[null], [7]]);
});
