import { TestBed } from '@angular/core/testing';
import { TagLabelView } from './tag-label';

it('shows the name beside its colour', async () => {
  const fixture = TestBed.createComponent(TagLabelView);
  fixture.componentRef.setInput('tag', { id: 1, name: 'Urgent', color: 1 });
  await fixture.whenStable();
  const label = fixture.nativeElement as HTMLElement;

  expect(label.textContent).toContain('Urgent');
  expect(label.querySelector<HTMLElement>('.dot')?.style.background).toBe('rgb(184, 71, 78)');
});
