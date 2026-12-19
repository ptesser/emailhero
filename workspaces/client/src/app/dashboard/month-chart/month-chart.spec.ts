import { TestBed } from '@angular/core/testing';
import { axisTop, MonthChart } from './month-chart';

it.each([
  [0, 2],
  [3, 4],
  [10, 10],
  [430, 500],
  [780, 800],
  [2057, 3000],
])('ends the axis of %d at %d', (value, top) => {
  expect(axisTop(value)).toBe(top);
});

it('draws both series on one scale and tells the figures of a month', async () => {
  const fixture = TestBed.createComponent(MonthChart);
  fixture.componentRef.setInput('months', [
    { month: '2026-11', received: 400, sent: 100 },
    { month: '2026-12', received: 1200, sent: 0 },
  ]);
  await fixture.whenStable();
  const chart = fixture.nativeElement as HTMLElement;

  const heights = [...chart.querySelectorAll<HTMLElement>('.bar')].map((b) => b.style.blockSize);
  expect(heights).toEqual(['20%', '5%', '60%', '0%']);
  expect(chart.querySelector('p')?.textContent).toContain('December 2026');

  chart.querySelector('button')!.dispatchEvent(new Event('focus'));
  await fixture.whenStable();
  expect(chart.querySelector('p')?.textContent).toMatch(/November 2026:\s*400 received, 100 sent/);
});
