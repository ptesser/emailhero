import { isolatedDocument } from './isolated-document';

it('puts its policy before anything of the message', () => {
  const { html } = isolatedDocument(
    '<html><head><meta http-equiv="Content-Security-Policy" content="img-src *"><style>p{color:red}</style></head><body><p>Hi</p></body></html>',
  );

  expect(html).toMatch(
    /^<!doctype html><meta http-equiv="Content-Security-Policy" content="default-src 'none'/,
  );
  expect(html).not.toContain('img-src *');
  expect(html).toContain('<style>p{color:red}</style>');
  expect(html).toContain('<p>Hi</p>');
});

it('drops what could call the web or move the page', () => {
  const { html } = isolatedDocument(
    '<link rel="dns-prefetch" href="//spy.example"><base href="https://spy.example"><meta http-equiv="refresh" content="0;url=https://spy.example"><script>spy()</script>',
  );

  expect(html).not.toContain('spy');
});

it('opens every link outside', () => {
  const { html } = isolatedDocument('<a href="https://example.com" target="_self">x</a>');

  expect(html).toContain('<a href="https://example.com" target="_blank">');
});

it.each([
  ['<img src="https://spy.example/pixel.gif">', true],
  ['<img src="//spy.example/pixel.gif">', true],
  ['<img src="data:image/gif;base64,AA">', false],
  ['<p>https://example.com</p>', false],
])('tells whether %s is blocked', (html, blocked) => {
  expect(isolatedDocument(html).blockedImages).toBe(blocked);
});
