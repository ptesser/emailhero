import { Component, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { TUI_DARK_MODE } from '@taiga-ui/core';
import { UndoNotice } from './undo-notice';

@Component({
  imports: [UndoNotice],
  template: `<app-undo-notice
    icon="@tui.send"
    [shown]="shown()"
    [duration]="1000"
    (closed)="closed()"
    (elapsed)="elapsed()"
    >{{ text }}</app-undo-notice
  >`,
})
class Host {
  readonly text = 'Sending';
  readonly shown = signal<unknown>(null);
  readonly closed = vi.fn();
  readonly elapsed = vi.fn();
}

afterEach(() => vi.useRealTimers());
beforeEach(() => localStorage.clear());

it('tells the user closing it apart from the time running out', () => {
  vi.useFakeTimers();
  const fixture = TestBed.createComponent(Host);
  const host = fixture.componentInstance;
  fixture.detectChanges();
  const notice = () => (fixture.nativeElement as HTMLElement).querySelector<HTMLElement>('.notice');
  expect(notice()).toBeNull();

  host.shown.set(1);
  fixture.detectChanges();
  expect(notice()?.textContent).toContain('Sending');
  notice()!.querySelector<HTMLElement>('.close')!.click();
  expect([host.closed.mock.calls.length, host.elapsed.mock.calls.length]).toEqual([1, 0]);

  vi.advanceTimersByTime(1000);
  expect(host.elapsed).toHaveBeenCalledOnce();
  vi.advanceTimersByTime(1000);
  expect(host.elapsed).toHaveBeenCalledOnce();
});

it('takes the opposite theme of the app, to stand out of it', () => {
  const fixture = TestBed.createComponent(Host);
  fixture.componentInstance.shown.set(1);
  fixture.detectChanges();
  const theme = () =>
    (fixture.nativeElement as HTMLElement).querySelector('.notice')?.getAttribute('tuiTheme');
  expect(theme()).toBe('dark');

  TestBed.inject(TUI_DARK_MODE).set(true);
  fixture.detectChanges();

  expect(theme()).toBe('light');
});
