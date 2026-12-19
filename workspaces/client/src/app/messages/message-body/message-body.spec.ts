import { TestBed } from '@angular/core/testing';
import { MessageBody } from './message-body';

async function render(html: string | null) {
  const fixture = TestBed.createComponent(MessageBody);
  fixture.componentRef.setInput('html', html);
  fixture.componentRef.setInput('text', 'Plain <b>text</b>');
  await fixture.whenStable();
  return fixture.nativeElement as HTMLElement;
}

it('keeps the HTML in a frame without scripts and without our origin', async () => {
  const body = await render('<p>Hi</p><img src="https://spy.example/pixel.gif">');
  const frame = body.querySelector('iframe')!;

  expect(frame.getAttribute('sandbox')).toBe('allow-popups');
  expect(frame.srcdoc).toContain('<p>Hi</p>');
  expect(body.textContent).toContain('images on the web are not loaded');
});

it('shows a message without HTML as text', async () => {
  const body = await render(null);

  expect(body.querySelector('iframe')).toBeNull();
  expect(body.querySelector('pre')?.textContent).toBe('Plain <b>text</b>');
});
