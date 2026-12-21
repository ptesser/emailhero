import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { ReconnectNote } from './reconnect-note';

it('names the accounts to connect again and sends to the accounts', async () => {
  TestBed.configureTestingModule({ providers: [provideRouter([])] });
  const fixture = TestBed.createComponent(ReconnectNote);
  fixture.componentRef.setInput('emails', ['ada@example.com', 'work@example.com']);
  await fixture.whenStable();
  const note = fixture.nativeElement as HTMLElement;

  expect(note.querySelector('strong')?.textContent).toBe('ada@example.com, work@example.com');
  expect(note.querySelector('a')?.getAttribute('href')).toBe('/accounts');
});
