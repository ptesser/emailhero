import { TestBed } from '@angular/core/testing';
import { MarkDone, MarkNotice } from './mark-notice';

function render() {
  vi.spyOn(window, 'matchMedia').mockReturnValue({
    matches: false,
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
  } as unknown as MediaQueryList);
  const fixture = TestBed.createComponent(MarkNotice);
  const undone = vi.fn();
  fixture.componentInstance.undone.subscribe(undone);
  const text = (done: MarkDone | null) => {
    fixture.componentRef.setInput('done', done);
    fixture.detectChanges();
    const element = fixture.nativeElement as HTMLElement;
    return element.querySelector('.notice')?.textContent?.replace(/\s+/g, ' ') ?? null;
  };
  return { fixture, text, undone };
}

it('tells what changed on how many conversations, and takes it back', () => {
  const { fixture, text, undone } = render();

  expect(text(null)).toBeNull();
  expect(
    text({ mark: { kind: 'label', name: 'Clients' }, added: true, conversations: 3 }),
  ).toContain('“Clients” put on 3 conversations.');
  expect(
    text({ mark: { kind: 'label', name: 'Clients' }, added: false, conversations: 1 }),
  ).toContain('“Clients” taken off the conversation.');
  expect(text({ mark: { kind: 'inbox' }, added: false, conversations: 2 })).toContain(
    '2 conversations archived.',
  );
  expect(text({ mark: { kind: 'starred' }, added: true, conversations: 1 })).toContain(
    'Conversation starred.',
  );
  (fixture.nativeElement as HTMLElement).querySelector<HTMLElement>('.undo')!.click();
  expect(undone).toHaveBeenCalled();
});
