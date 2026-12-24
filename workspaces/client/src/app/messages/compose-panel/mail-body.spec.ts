import { MessageDetail } from '../../core/desktop';
import { escapeHtml, mailBody, quoteHtml, quotePieces, shortName } from './mail-body';

const message = {
  senderName: 'Bob <Verdi>',
  senderAddress: 'bob@shop.example',
  subject: 'Fattura & co',
  text: 'Riga 1\nRiga <2>',
  html: null,
  recipients: [{ kind: 'to', name: 'Ada', address: 'ada@example.com' }],
} as unknown as MessageDetail;

it('escapes text for HTML', () => {
  expect(escapeHtml(`<a href="x">Tom & Ada's</a>`)).toBe(
    '&lt;a href=&quot;x&quot;&gt;Tom &amp; Ada&#39;s&lt;/a&gt;',
  );
});

it('quotes the text of a message answered', () => {
  const quote = quoteHtml('reply', message, '1 mar 2026');

  expect(quote).toContain('On 1 mar 2026, Bob &lt;Verdi&gt; &lt;bob@shop.example&gt; wrote:');
  expect(quote).toContain('<blockquote');
  expect(quote).toContain('Riga 1<br>Riga &lt;2&gt;');
});

it('puts the head of a forwarded message above its body, without its document head', () => {
  const html = '<html><head><style>p{}</style></head><body><p>Ciao</p></body></html>';
  const quote = quoteHtml('forward', { ...message, html }, '1 mar 2026');

  expect(quote).toContain('Forwarded message');
  expect(quote).toContain('Subject: Fattura &amp; co');
  expect(quote).toContain('To: Ada');
  expect(quote).toContain('<p>Ciao</p>');
  expect(quote).not.toContain('<style>');
});

it('quotes nothing in a new mail', () => {
  expect(quoteHtml('new', message, '')).toBe('');
  expect(quoteHtml('reply', null, '')).toBe('');
});

it('joins what was written, the signature and the quote', () => {
  expect(mailBody('<p>Grazie</p>', '<b>Ada</b>', '<p>q</p>')).toBe(
    '<p>Grazie</p><br><div class="signature"><b>Ada</b></div><br><p>q</p>',
  );
  expect(mailBody('<p>Grazie</p>', null, '')).toBe('<p>Grazie</p>');
});

it('names a recipient by name when there is one', () => {
  expect(shortName('Bob Verdi <bob@shop.example>')).toBe('Bob Verdi');
  expect(shortName('"Verdi, Bob" <bob@shop.example>')).toBe('Verdi, Bob');
  expect(shortName('<bob@shop.example>')).toBe('bob@shop.example');
  expect(shortName('bob@shop.example')).toBe('bob@shop.example');
});

it('cuts the text of a message into one quote for each paragraph', () => {
  const text = 'Ciao Ada,\n\nla voce 12 non torna\ne la 18 nemmeno.\n\n\nGrazie <Bob>';

  expect(quotePieces({ ...message, text }, '1 mar 2026')).toBe(
    '<p>On 1 mar 2026, Bob &lt;Verdi&gt; &lt;bob@shop.example&gt; wrote:</p>' +
      '<blockquote><p>Ciao Ada,</p></blockquote>' +
      '<blockquote><p>la voce 12 non torna<br>e la 18 nemmeno.</p></blockquote>' +
      '<blockquote><p>Grazie &lt;Bob&gt;</p></blockquote>',
  );
});

it('cuts a message in HTML by its blocks, keeping only the text', () => {
  const html =
    '<html><head><style>p{}</style></head><body><p>Ciao <b>Ada</b>,</p><div>riga 1<br>riga 2</div></body></html>';

  expect(quotePieces({ ...message, html }, '')).toContain(
    '<blockquote><p>Ciao Ada,</p></blockquote><blockquote><p>riga 1<br>riga 2</p></blockquote>',
  );
});
