import { TestBed } from '@angular/core/testing';
import { ArrivalMap } from './arrival-map';

async function render(busy: Record<string, number>) {
  const arrivals = Array.from({ length: 7 }, (_, day) =>
    Array.from({ length: 12 }, (_, slot) => busy[`${day}-${slot}`] ?? 0),
  );
  const fixture = TestBed.createComponent(ArrivalMap);
  fixture.componentRef.setInput('arrivals', arrivals);
  await fixture.whenStable();
  return { fixture, map: fixture.nativeElement as HTMLElement };
}

it('starts from the busiest moment and follows the pointer', async () => {
  const { fixture, map } = await render({ '1-5': 40, '2-0': 1 });
  const detail = () => map.querySelector('footer span')?.textContent.replace(/\s+/g, ' ').trim();
  expect(detail()).toBe('Tuesday, 10–12: 40 messages');

  map.querySelectorAll('tbody tr')[2].querySelector('td')!.dispatchEvent(new Event('mouseenter'));
  await fixture.whenStable();
  expect(detail()).toBe('Wednesday, 0–2: 1 message');
});

it('keeps the palest colour for nothing at all', async () => {
  const { map } = await render({ '0-0': 1000, '0-1': 1 });
  const colors = [...map.querySelectorAll<HTMLElement>('.slot')].map((s) => s.style.background);

  expect(new Set(colors.slice(0, 3)).size).toBe(3);
  expect(colors[2]).toBe(colors[83]);
});

it('works without any mail', async () => {
  const { map } = await render({});

  expect(map.textContent).toContain('no message');
});
