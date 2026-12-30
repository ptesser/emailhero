import { TestBed } from '@angular/core/testing';
import { shownFor, TrashedView, TrashNotice } from './trash-notice';

afterEach(() => vi.useRealTimers());

async function render(reduced = false) {
  vi.useFakeTimers();
  vi.spyOn(window, 'matchMedia').mockReturnValue({
    matches: reduced,
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
  } as unknown as MediaQueryList);
  const fixture = TestBed.createComponent(TrashNotice);
  fixture.componentRef.setInput('trashed', null);
  const undone = vi.fn();
  const closed = vi.fn();
  fixture.componentInstance.undone.subscribe(undone);
  fixture.componentInstance.closed.subscribe(closed);
  const notice = () => (fixture.nativeElement as HTMLElement).querySelector<HTMLElement>('.notice');
  const show = (trashed: TrashedView | null) => {
    fixture.componentRef.setInput('trashed', trashed);
    fixture.detectChanges();
  };
  const wait = (ms: number) => {
    vi.advanceTimersByTime(ms);
    fixture.detectChanges();
  };
  fixture.detectChanges();
  return { notice, show, wait, undone, closed };
}

it('says nothing until mail goes to the trash', async () => {
  const { notice } = await render();
  expect(notice()).toBeNull();
});

it('tells how many messages went, and takes them back', async () => {
  const { notice, show, undone } = await render();

  show({ conversation: true, conversations: 1, messages: 3 });
  expect(notice()?.textContent).toContain('Conversation of 3 messages moved to the trash.');
  notice()!.querySelector<HTMLElement>('.undo')!.click();

  expect(undone).toHaveBeenCalledOnce();
});

it('tells how many conversations went together', async () => {
  const { notice, show } = await render();

  show({ conversation: true, conversations: 3, messages: 7 });

  expect(notice()?.textContent).toContain('3 conversations moved to the trash.');
});

it('closes once the time is over, and shows it running out', async () => {
  const { notice, show, wait, closed } = await render();
  show({ conversation: false, conversations: 1, messages: 1 });
  expect(notice()?.textContent).toContain('Message moved to the trash.');

  wait(shownFor / 2);
  expect(notice()!.querySelector<HTMLElement>('.left')!.style.inlineSize).toBe('50%');
  expect(closed).not.toHaveBeenCalled();
  wait(shownFor / 2);

  expect(closed).toHaveBeenCalledOnce();
});

it('waits while the pointer rests on it, and starts again for a new deletion', async () => {
  const { notice, show, wait, closed } = await render();
  show({ conversation: false, conversations: 1, messages: 1 });
  wait(shownFor / 2);

  notice()!.dispatchEvent(new Event('mouseenter'));
  wait(shownFor);
  expect(closed).not.toHaveBeenCalled();
  notice()!.dispatchEvent(new Event('mouseleave'));
  show({ conversation: true, conversations: 1, messages: 2 });
  wait(shownFor - 1000);
  expect(closed).not.toHaveBeenCalled();
  wait(1000);

  expect(closed).toHaveBeenCalledOnce();
});

it('tells the seconds left instead of moving when motion is reduced', async () => {
  const { notice, show, wait } = await render(true);
  show({ conversation: false, conversations: 1, messages: 1 });
  wait(2000);

  expect(notice()!.querySelector('.time')).toBeNull();
  expect(notice()!.querySelector('.seconds')?.textContent).toBe('6 s');
});
