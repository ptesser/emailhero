import { TestBed } from '@angular/core/testing';
import { StatTile } from './stat-tile';

it('shows a figure with its label and its note', async () => {
  const fixture = TestBed.createComponent(StatTile);
  fixture.componentRef.setInput('label', 'Sent');
  fixture.componentRef.setInput('value', '1,200');
  fixture.componentRef.setInput('note', '3 a day');
  await fixture.whenStable();

  expect((fixture.nativeElement as HTMLElement).textContent).toMatch(/Sent\s*1,200\s*3 a day/);
});
