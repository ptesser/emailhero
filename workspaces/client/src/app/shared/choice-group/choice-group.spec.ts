import { TestBed } from '@angular/core/testing';
import { ChoiceGroup } from './choice-group';

it('tells which alternative is on and which one is chosen', async () => {
  const fixture = TestBed.createComponent(ChoiceGroup<string>);
  fixture.componentRef.setInput('label', 'Size');
  fixture.componentRef.setInput('choices', [
    { value: 's', name: 'Small' },
    { value: 'l', name: 'Large' },
  ]);
  fixture.componentRef.setInput('selected', 's');
  const chosen = vi.fn();
  fixture.componentInstance.chosen.subscribe(chosen);
  await fixture.whenStable();
  const [small, large] = (fixture.nativeElement as HTMLElement).querySelectorAll('button');

  expect(small.getAttribute('aria-pressed')).toBe('true');
  large.click();

  expect(chosen).toHaveBeenCalledWith('l');
});
